//! 主机可用性 SLA / 停机统计。
//!
//! 双口径分开统计：
//! - A 口径（主机可用率）：Agent 不可达（Zabbix 接口可用性 status = 2）累计 `down_seconds`
//! - B 口径（业务可用率）：指定严重度以上的未恢复 problem 持续累计 `degraded_seconds`
//!
//! Zabbix 侧 history / event 都有保留期，无法回溯长周期，所以由 Gateway 定时采样，
//! 按采样间隔把秒数累加进 `monitor_host_availability_daily`，报表只读本地表。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Duration as ChronoDuration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::Row;

use crate::auth;
use crate::error::AppError;
use crate::license_routes;
use crate::monitor_routes::ctl_request;
use crate::routes::AppState;

/// 报表按本地自然日聚合。平台部署在 Asia/Shanghai（UTC+8）。
const LOCAL_UTC_OFFSET_HOURS: i64 = 8;
/// 单次采样最多计入的秒数倍数。Gateway 重启 / 长时间卡顿时不把空档误算成主机在线。
const MAX_DELTA_FACTOR: i64 = 2;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/monitor/sla/daily", get(daily))
        .route("/api/monitor/sla/summary", get(summary))
}

// ---------------------------------------------------------------- 采样调度

/// 上一轮采样得到的主机状态。用于把本轮时间差记到上一轮状态上。
#[derive(Clone)]
struct HostState {
    hostname: String,
    up: bool,
    degraded: bool,
    at: DateTime<Utc>,
}

/// 一轮内按 (实例, 主机, 日期) 汇总的增量
struct AccRow {
    hostname: String,
    up: i64,
    down: i64,
    degraded: i64,
    down_events: i64,
    degraded_events: i64,
}

pub async fn start_scheduler(state: Arc<AppState>) {
    let cfg = state.config.monitor_sla.clone();
    if !cfg.enabled {
        tracing::info!(target: "monitor_sla", "scheduler disabled (monitor_sla.enabled = false)");
        return;
    }
    let interval_secs = cfg.interval_secs.max(30);
    let min_severity = cfg.degraded_min_severity.min(5);

    tracing::info!(
        target: "monitor_sla",
        "scheduler started (interval={}s, degraded_min_severity={})",
        interval_secs, min_severity
    );

    // 启动后先等一会，避开 CMDB 同步 / 通知清理等启动任务抢连接
    tokio::time::sleep(Duration::from_secs(15)).await;

    let mut prev: HashMap<String, HostState> = HashMap::new();
    let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut round_no: u64 = 0;

    loop {
        ticker.tick().await;
        round_no += 1;
        match run_round(&state, &mut prev, interval_secs, min_severity).await {
            Ok((hosts, written)) => {
                // 前两轮打 info 便于确认起量；之后降为 debug 避免刷日志
                if round_no <= 2 {
                    tracing::info!(
                        target: "monitor_sla",
                        "round #{}: sampled {} host(s), wrote {} row(s)",
                        round_no, hosts, written
                    );
                } else {
                    tracing::debug!(
                        target: "monitor_sla",
                        "round #{}: sampled {} host(s), wrote {} row(s)",
                        round_no, hosts, written
                    );
                }
            }
            Err(e) => tracing::warn!(target: "monitor_sla", "round failed: {}", e),
        }
    }
}

/// 单轮采样并累加落库。返回 (本轮采样主机数, 写入的聚合行数)。
async fn run_round(
    state: &AppState,
    prev: &mut HashMap<String, HostState>,
    interval_secs: u64,
    min_severity: u32,
) -> anyhow::Result<(usize, usize)> {
    let now = Utc::now();
    let max_delta = (interval_secs as i64) * MAX_DELTA_FACTOR;

    let instances = ctl_request(state, reqwest::Method::GET, "/api/instances", None, None).await?;
    let instance_list = instances
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if instance_list.is_empty() {
        return Ok((0, 0));
    }

    let mut acc: HashMap<(String, String, NaiveDate), AccRow> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();

    for inst in instance_list {
        let code = inst
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if code.is_empty() {
            continue;
        }
        let roster_path = format!("/api/instances/{code}/hosts");
        let roster = match ctl_request(
            state,
            reqwest::Method::GET,
            &roster_path,
            Some("page=1&pageSize=5000"),
            None,
        )
        .await
        {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(target: "monitor_sla", "拉取实例 {} 主机列表失败: {}", code, e);
                continue;
            }
        };
        let items = roster
            .get("data")
            .and_then(|d| d.get("items"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        for item in items {
            let host_id = item
                .get("hostId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if host_id.is_empty() {
                continue;
            }
            // 未启用监控的主机无从判断通断，不纳入可用率分母
            if item.get("status").and_then(Value::as_str) == Some("1") {
                continue;
            }
            // 无 Agent 接口的主机（纯 SNMP 等）不参与 A 口径
            let Some(zbx) = item.get("availability").and_then(|a| a.get("zbx")) else {
                continue;
            };
            if zbx.is_null() {
                continue;
            }
            let iface_status = zbx.get("status").and_then(Value::as_i64).unwrap_or(0);
            let up = iface_status != 2;
            let hostname = item
                .get("hostname")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();

            // 已停机的主机不查 problem：这分钟只记 A 口径停机
            let degraded = if up {
                match host_degraded(state, &code, &host_id, min_severity).await {
                    Some(v) => v,
                    // 取不到 problem 时沿用上一轮状态，避免误判恢复
                    None => prev.get(&format!("{code}/{host_id}")).map(|p| p.degraded).unwrap_or(false),
                }
            } else {
                false
            };

            let key = format!("{code}/{host_id}");
            seen.insert(key.clone());
            if let Some(old) = prev.get(&key) {
                let delta = (now - old.at).num_seconds().clamp(0, max_delta);
                if delta > 0 {
                    let date = local_date(old.at);
                    let entry = acc
                        .entry((code.clone(), host_id.clone(), date))
                        .or_insert_with(|| AccRow {
                            hostname: old.hostname.clone(),
                            up: 0,
                            down: 0,
                            degraded: 0,
                            down_events: 0,
                            degraded_events: 0,
                        });
                    if !hostname.is_empty() {
                        entry.hostname = hostname.clone();
                    }
                    // 时间差记到上一轮状态上
                    if !old.up {
                        entry.down += delta;
                    } else if old.degraded {
                        entry.degraded += delta;
                    } else {
                        entry.up += delta;
                    }
                    if old.up && !up {
                        entry.down_events += 1;
                    }
                    if old.up && up && !old.degraded && degraded {
                        entry.degraded_events += 1;
                    }
                }
            }
            prev.insert(
                key,
                HostState {
                    hostname,
                    up,
                    degraded,
                    at: now,
                },
            );
        }
    }

    // 已被删除 / 停用的主机不再参与后续累加
    prev.retain(|k, _| seen.contains(k));
    let sampled = seen.len();

    let mut written = 0usize;
    for ((instance, host_id, date), row) in acc {
        let total = row.up + row.down + row.degraded;
        if total <= 0 {
            continue;
        }
        sqlx::query(
            "INSERT INTO monitor_host_availability_daily \
             (instance_code, host_id, hostname, stat_date, total_seconds, up_seconds, down_seconds, \
              degraded_seconds, down_events, degraded_events, calc_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, UTC_TIMESTAMP()) \
             ON DUPLICATE KEY UPDATE \
               hostname = VALUES(hostname), \
               total_seconds = total_seconds + VALUES(total_seconds), \
               up_seconds = up_seconds + VALUES(up_seconds), \
               down_seconds = down_seconds + VALUES(down_seconds), \
               degraded_seconds = degraded_seconds + VALUES(degraded_seconds), \
               down_events = down_events + VALUES(down_events), \
               degraded_events = degraded_events + VALUES(degraded_events), \
               calc_at = UTC_TIMESTAMP()",
        )
        .bind(&instance)
        .bind(&host_id)
        .bind(&row.hostname)
        .bind(date.to_string())
        .bind(total)
        .bind(row.up)
        .bind(row.down)
        .bind(row.degraded)
        .bind(row.down_events)
        .bind(row.degraded_events)
        .execute(&state.db)
        .await
        .map_err(|e| anyhow::anyhow!("写入可用性日聚合失败: {e}"))?;
        written += 1;
    }

    Ok((sampled, written))
}

/// 主机是否存在严重度达到阈值的未恢复 problem。取不到返回 None。
async fn host_degraded(
    state: &AppState,
    code: &str,
    host_id: &str,
    min_severity: u32,
) -> Option<bool> {
    let path = format!("/api/instances/{code}/hosts/{host_id}/problems");
    match ctl_request(state, reqwest::Method::GET, &path, None, None).await {
        Ok(v) => Some(
            v.get("data")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter().any(|p| {
                        p.get("severity")
                            .and_then(Value::as_str)
                            .and_then(|s| s.parse::<u32>().ok())
                            .map(|sv| sv >= min_severity)
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false),
        ),
        Err(e) => {
            tracing::debug!(
                target: "monitor_sla",
                "查询 {}/{} 未恢复问题失败: {}", code, host_id, e
            );
            None
        }
    }
}

fn local_date(ts: DateTime<Utc>) -> NaiveDate {
    (ts + ChronoDuration::hours(LOCAL_UTC_OFFSET_HOURS)).date_naive()
}

// ---------------------------------------------------------------- 查询 API

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RangeQuery {
    from: Option<String>,
    to: Option<String>,
    instance_code: Option<String>,
    hostname: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

struct Range {
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DailyRow {
    instance_code: String,
    host_id: String,
    hostname: String,
    stat_date: String,
    total_seconds: i64,
    up_seconds: i64,
    down_seconds: i64,
    degraded_seconds: i64,
    /// A 口径：(total - down) / total，百分比
    uptime_ratio: Option<f64>,
    /// B 口径：(total - down - degraded) / total，百分比
    biz_uptime_ratio: Option<f64>,
    down_events: i64,
    degraded_events: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryRow {
    instance_code: String,
    host_id: String,
    hostname: String,
    days: i64,
    first_date: String,
    last_date: String,
    total_seconds: i64,
    up_seconds: i64,
    down_seconds: i64,
    degraded_seconds: i64,
    uptime_ratio: Option<f64>,
    biz_uptime_ratio: Option<f64>,
    down_events: i64,
    degraded_events: i64,
}

fn parse_range(q: &RangeQuery) -> Result<Range, AppError> {
    let today = local_date(Utc::now());
    let to = match q.to.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map_err(|_| AppError::bad("结束日期格式应为 YYYY-MM-DD"))?,
        None => today,
    };
    let from = match q.from.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map_err(|_| AppError::bad("开始日期格式应为 YYYY-MM-DD"))?,
        None => to - ChronoDuration::days(29),
    };
    if from > to {
        return Err(AppError::bad("开始日期不能晚于结束日期"));
    }
    if (to - from).num_days() > 366 {
        return Err(AppError::bad("统计跨度不能超过 366 天"));
    }
    Ok(Range { from, to })
}

/// 拼接 WHERE 子句与对应绑定值（日期用 YYYY-MM-DD 字符串比较，MySQL 可隐式转换）
fn build_where(q: &RangeQuery, r: &Range) -> (String, Vec<String>) {
    let mut sql = String::from(" WHERE stat_date BETWEEN ? AND ?");
    let mut binds = vec![r.from.to_string(), r.to.to_string()];
    if let Some(code) = q
        .instance_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        sql.push_str(" AND instance_code = ?");
        binds.push(code.to_string());
    }
    if let Some(h) = q.hostname.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND hostname LIKE ?");
        binds.push(format!("%{h}%"));
    }
    (sql, binds)
}

fn ratio(part: i64, total: i64) -> Option<f64> {
    if total <= 0 {
        return None;
    }
    Some(((part as f64) * 100.0 / (total as f64) * 1000.0).round() / 1000.0)
}

fn sla_meta(state: &AppState) -> Value {
    let cfg = &state.config.monitor_sla;
    json!({
        "enabled": cfg.enabled,
        "intervalSecs": cfg.interval_secs.max(30),
        "degradedMinSeverity": cfg.degraded_min_severity.min(5),
        "localOffsetHours": LOCAL_UTC_OFFSET_HOURS,
    })
}

/// GET /api/monitor/sla/daily — 按日明细（分页）
async fn daily(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
    Query(q): Query<RangeQuery>,
) -> Result<Json<Value>, AppError> {
    permit(&state, &auth).await?;
    let range = parse_range(&q)?;
    let (where_sql, binds) = build_where(&q, &range);
    let page = q.page.unwrap_or(1).clamp(1, 100_000);
    let page_size = q.page_size.unwrap_or(50).clamp(1, 500);

    let count_sql = format!("SELECT COUNT(*) AS c FROM monitor_host_availability_daily{where_sql}");
    let mut count_query = sqlx::query(&count_sql);
    for b in &binds {
        count_query = count_query.bind(b);
    }
    let total: i64 = count_query
        .fetch_one(&state.db)
        .await
        .map_err(|e| AppError::internal(format!("统计可用性明细失败: {e}")))?
        .try_get("c")
        .unwrap_or(0);

    let list_sql = format!(
        "SELECT instance_code, host_id, hostname, stat_date, \
                CAST(total_seconds AS SIGNED) AS total_seconds, \
                CAST(up_seconds AS SIGNED) AS up_seconds, \
                CAST(down_seconds AS SIGNED) AS down_seconds, \
                CAST(degraded_seconds AS SIGNED) AS degraded_seconds, \
                CAST(down_events AS SIGNED) AS down_events, \
                CAST(degraded_events AS SIGNED) AS degraded_events \
         FROM monitor_host_availability_daily{where_sql} \
         ORDER BY stat_date DESC, instance_code, hostname \
         LIMIT ? OFFSET ?"
    );
    let mut list_query = sqlx::query(&list_sql);
    for b in &binds {
        list_query = list_query.bind(b);
    }
    let rows = list_query
        .bind(page_size)
        .bind((page - 1) * page_size)
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::internal(format!("查询可用性明细失败: {e}")))?;

    let items: Vec<DailyRow> = rows
        .into_iter()
        .map(|r| {
            let total_seconds: i64 = r.try_get("total_seconds").unwrap_or(0);
            let down: i64 = r.try_get("down_seconds").unwrap_or(0);
            let degraded: i64 = r.try_get("degraded_seconds").unwrap_or(0);
            DailyRow {
                instance_code: r.try_get("instance_code").unwrap_or_default(),
                host_id: r.try_get("host_id").unwrap_or_default(),
                hostname: r.try_get("hostname").unwrap_or_default(),
                stat_date: r
                    .try_get::<NaiveDate, _>("stat_date")
                    .map(|d| d.to_string())
                    .unwrap_or_default(),
                total_seconds,
                up_seconds: r.try_get("up_seconds").unwrap_or(0),
                down_seconds: down,
                degraded_seconds: degraded,
                uptime_ratio: ratio(total_seconds - down, total_seconds),
                biz_uptime_ratio: ratio(total_seconds - down - degraded, total_seconds),
                down_events: r.try_get("down_events").unwrap_or(0),
                degraded_events: r.try_get("degraded_events").unwrap_or(0),
            }
        })
        .collect();

    Ok(Json(json!({
        "code": 0,
        "data": {
            "items": items,
            "total": total,
            "page": page,
            "pageSize": page_size,
            "from": range.from.to_string(),
            "to": range.to.to_string(),
            "meta": sla_meta(&state),
        }
    })))
}

/// GET /api/monitor/sla/summary — 按主机在区间内汇总
async fn summary(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
    Query(q): Query<RangeQuery>,
) -> Result<Json<Value>, AppError> {
    permit(&state, &auth).await?;
    let range = parse_range(&q)?;
    let (where_sql, binds) = build_where(&q, &range);

    let sql = format!(
        "SELECT instance_code, host_id, hostname, \
                COUNT(DISTINCT stat_date) AS days, \
                MIN(stat_date) AS first_date, MAX(stat_date) AS last_date, \
                CAST(SUM(total_seconds) AS SIGNED) AS total_seconds, \
                CAST(SUM(up_seconds) AS SIGNED) AS up_seconds, \
                CAST(SUM(down_seconds) AS SIGNED) AS down_seconds, \
                CAST(SUM(degraded_seconds) AS SIGNED) AS degraded_seconds, \
                CAST(SUM(down_events) AS SIGNED) AS down_events, \
                CAST(SUM(degraded_events) AS SIGNED) AS degraded_events \
         FROM monitor_host_availability_daily{where_sql} \
         GROUP BY instance_code, host_id, hostname \
         ORDER BY hostname, host_id"
    );
    let mut query = sqlx::query(&sql);
    for b in &binds {
        query = query.bind(b);
    }
    let rows = query
        .fetch_all(&state.db)
        .await
        .map_err(|e| AppError::internal(format!("查询可用性汇总失败: {e}")))?;

    let items: Vec<SummaryRow> = rows
        .into_iter()
        .map(|r| {
            let total_seconds: i64 = r.try_get("total_seconds").unwrap_or(0);
            let down: i64 = r.try_get("down_seconds").unwrap_or(0);
            let degraded: i64 = r.try_get("degraded_seconds").unwrap_or(0);
            SummaryRow {
                instance_code: r.try_get("instance_code").unwrap_or_default(),
                host_id: r.try_get("host_id").unwrap_or_default(),
                hostname: r.try_get("hostname").unwrap_or_default(),
                days: r.try_get("days").unwrap_or(0),
                first_date: r
                    .try_get::<NaiveDate, _>("first_date")
                    .map(|d| d.to_string())
                    .unwrap_or_default(),
                last_date: r
                    .try_get::<NaiveDate, _>("last_date")
                    .map(|d| d.to_string())
                    .unwrap_or_default(),
                total_seconds,
                up_seconds: r.try_get("up_seconds").unwrap_or(0),
                down_seconds: down,
                degraded_seconds: degraded,
                uptime_ratio: ratio(total_seconds - down, total_seconds),
                biz_uptime_ratio: ratio(total_seconds - down - degraded, total_seconds),
                down_events: r.try_get("down_events").unwrap_or(0),
                degraded_events: r.try_get("degraded_events").unwrap_or(0),
            }
        })
        .collect();

    Ok(Json(json!({
        "code": 0,
        "data": {
            "items": items,
            "from": range.from.to_string(),
            "to": range.to.to_string(),
            "meta": sla_meta(&state),
        }
    })))
}

async fn permit(state: &AppState, auth: &auth::AuthUser) -> Result<(), AppError> {
    auth::require_permission(auth, "monitor:sla")?;
    license_routes::require_active_license(&state.db).await?;
    Ok(())
}
