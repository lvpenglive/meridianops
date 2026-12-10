//! 菜单管理路由
//!
//! ## 端点
//!   GET    /api/menus/sidebar              侧栏可见菜单树（已登录）
//!   GET    /api/menus/permission-map       权限码→菜单分组（已登录，角色分配用）
//!   GET    /api/menus/allowed-paths        可挂载的前端路由白名单（menu_mgmt:read）
//!   GET    /api/menus                      管理列表含隐藏（menu_mgmt:read）
//!   POST   /api/menus                      新增（menu_mgmt:create）
//!   PUT    /api/menus/:id                  编辑（menu_mgmt:update）
//!   DELETE /api/menus/:id                  删除（menu_mgmt:delete）

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::Row;
use uuid::Uuid;

use crate::audit;
use crate::auth;
use crate::error::AppError;
use crate::routes::AppState;

/// 前端已有、允许挂到侧栏的路由（与 portal/src/router/index.ts 对齐；不含详情页）
const ALLOWED_PATHS: &[&str] = &[
    "/dashboard",
    "/overview",
    "/report",
    "/audit",
    "/cost",
    "/assets",
    "/cmdb/models",
    "/cmdb/relation-types",
    "/topology",
    "/sync-sources",
    "/containers",
    "/database",
    "/config",
    "/alerts",
    "/alerts/screen",
    "/notification/channels",
    "/notification/sms-strategies",
    "/notification/alert-groups",
    "/notification/logs",
    "/logs",
    "/aiops",
    "/monitor",
    "/monitor/agents",
    "/monitor/templates",
    "/monitor/agent-packages",
    "/jobs",
    "/ops-tools",
    "/system/credentials",
    "/tickets",
    "/tickets/stats",
    "/workflows",
    "/knowledge",
    "/system/users",
    "/system/roles",
    "/system/departments",
    "/system",
    "/system/components",
    "/system/api-tokens",
    "/system/dict",
    "/system/license",
    "/system/menus",
];

/// 禁止删除的菜单路径（菜单管理自身）
const PROTECTED_PATHS: &[&str] = &["/system/menus"];

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/menus/sidebar", get(list_sidebar))
        .route("/api/menus/permission-map", get(permission_map))
        .route("/api/menus/allowed-paths", get(list_allowed_paths))
        .route("/api/menus", get(list_menus).post(create_menu))
        .route(
            "/api/menus/:id",
            axum::routing::put(update_menu).delete(delete_menu),
        )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateMenuRequest {
    #[serde(default)]
    parent_id: Option<String>,
    node_type: String,
    title: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    sort_order: i32,
    #[serde(default = "default_true")]
    visible: bool,
    #[serde(default)]
    planned: bool,
    #[serde(default)]
    permission_code: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateMenuRequest {
    title: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    sort_order: Option<i32>,
    #[serde(default)]
    visible: Option<bool>,
    #[serde(default)]
    planned: Option<bool>,
    #[serde(default)]
    permission_code: Option<String>,
    /// 仅 item 可改父级；group 忽略
    #[serde(default)]
    parent_id: Option<String>,
}

fn default_true() -> bool {
    true
}

fn row_to_menu(r: &sqlx::mysql::MySqlRow) -> serde_json::Value {
    let created = r
        .try_get::<chrono::NaiveDateTime, _>("created_at")
        .ok()
        .map(|t| t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .or_else(|| r.try_get::<String, _>("created_at").ok())
        .unwrap_or_default();
    let updated = r
        .try_get::<chrono::NaiveDateTime, _>("updated_at")
        .ok()
        .map(|t| t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .or_else(|| r.try_get::<String, _>("updated_at").ok())
        .unwrap_or_default();
    serde_json::json!({
        "id": r.try_get::<String, _>("id").unwrap_or_default(),
        "parentId": r.try_get::<Option<String>, _>("parent_id").unwrap_or(None),
        "nodeType": r.try_get::<String, _>("node_type").unwrap_or_default(),
        "title": r.try_get::<String, _>("title").unwrap_or_default(),
        "path": r.try_get::<Option<String>, _>("path").unwrap_or(None),
        "icon": r.try_get::<Option<String>, _>("icon").unwrap_or(None),
        "sortOrder": r.try_get::<i64, _>("sort_order").unwrap_or(0),
        "visible": r.try_get::<i64, _>("visible").unwrap_or(1) == 1,
        "planned": r.try_get::<i64, _>("planned").unwrap_or(0) == 1,
        "permissionCode": r.try_get::<Option<String>, _>("permission_code").unwrap_or(None),
        "createdAt": created,
        "updatedAt": updated,
    })
}

fn build_tree(rows: &[sqlx::mysql::MySqlRow], only_visible: bool) -> Vec<serde_json::Value> {
    let mut groups: Vec<serde_json::Value> = Vec::new();
    let mut children_map: HashMap<String, Vec<serde_json::Value>> = HashMap::new();

    for r in rows {
        let node_type = r.try_get::<String, _>("node_type").unwrap_or_default();
        let visible = r.try_get::<i64, _>("visible").unwrap_or(1) == 1;
        if only_visible && !visible {
            continue;
        }
        let mut item = row_to_menu(r);
        if node_type == "group" {
            item
                .as_object_mut()
                .map(|o| o.insert("children".into(), serde_json::json!([])));
            groups.push(item);
        } else if let Some(pid) = r.try_get::<Option<String>, _>("parent_id").ok().flatten() {
            children_map.entry(pid).or_default().push(item);
        }
    }

    for g in &mut groups {
        let id = g.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if let Some(children) = children_map.remove(&id) {
            if let Some(obj) = g.as_object_mut() {
                obj.insert("children".into(), serde_json::Value::Array(children));
            }
        }
    }
    groups
}

fn is_allowed_path(path: &str) -> bool {
    ALLOWED_PATHS.contains(&path)
}

fn path_to_perm_slug(path: &str) -> String {
    path.trim_start_matches('/')
        .replace('/', "_")
        .replace('-', "_")
        .to_lowercase()
}

async fn ensure_permission_exists(
    db: &sqlx::MySqlPool,
    code: &str,
) -> Result<(), AppError> {
    let row = sqlx::query("SELECT id FROM permissions WHERE code = ?")
        .bind(code)
        .fetch_optional(db)
        .await?;
    if row.is_none() {
        return Err(AppError::bad(&format!("权限码不存在: {}", code)));
    }
    Ok(())
}

/// 若未指定 permission_code，为叶子菜单自动创建 menu_<slug>:read，并只授给 admin
async fn ensure_or_create_permission(
    db: &sqlx::MySqlPool,
    title: &str,
    path: &str,
    permission_code: Option<&str>,
    parent_title: Option<&str>,
) -> Result<String, AppError> {
    if let Some(code) = permission_code.map(str::trim).filter(|s| !s.is_empty()) {
        ensure_permission_exists(db, code).await?;
        return Ok(code.to_string());
    }

    let slug = path_to_perm_slug(path);
    let code = format!("menu_{}:read", slug);
    let existing = sqlx::query("SELECT id FROM permissions WHERE code = ?")
        .bind(&code)
        .fetch_optional(db)
        .await?;
    if existing.is_some() {
        return Ok(code);
    }

    let id = Uuid::new_v4().to_string();
    let module = parent_title.unwrap_or("菜单").to_string();
    let name = format!("查看{}", title);
    let desc = format!("打开{}菜单", title);
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO permissions (id, code, name, module, description, created_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&code)
    .bind(&name)
    .bind(&module)
    .bind(&desc)
    .bind(&now)
    .execute(db)
    .await?;

    // 仅授给内置 admin
    sqlx::query(
        "INSERT IGNORE INTO role_permissions (role_id, permission_id) VALUES (?, ?)",
    )
    .bind("00000000-0000-0000-0000-000000000001")
    .bind(&id)
    .execute(db)
    .await?;

    Ok(code)
}

async fn parent_title(db: &sqlx::MySqlPool, parent_id: &str) -> Result<Option<String>, AppError> {
    let row = sqlx::query("SELECT title FROM sys_menus WHERE id = ?")
        .bind(parent_id)
        .fetch_optional(db)
        .await?;
    Ok(row.and_then(|r| r.try_get::<String, _>("title").ok()))
}

/// GET /api/menus/sidebar
async fn list_sidebar(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let _ = auth;
    let rows = sqlx::query(
        "SELECT id, parent_id, node_type, title, path, icon, sort_order, visible, planned, \
         permission_code, created_at, updated_at \
         FROM sys_menus ORDER BY sort_order, title",
    )
    .fetch_all(&state.db)
    .await?;

    let tree = build_tree(&rows, true);
    Ok(Json(serde_json::json!({ "code": 0, "data": tree })))
}

/// GET /api/menus/permission-map — 供角色「分配权限」对话框按菜单分组
async fn permission_map(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let _ = auth;
    let rows = sqlx::query(
        "SELECT c.permission_code AS permission_code, p.title AS parent_title, c.title AS child_title, c.planned AS planned \
         FROM sys_menus c \
         LEFT JOIN sys_menus p ON p.id = c.parent_id \
         WHERE c.node_type = 'item' AND c.permission_code IS NOT NULL AND c.permission_code <> '' \
         ORDER BY p.sort_order, c.sort_order",
    )
    .fetch_all(&state.db)
    .await?;

    let mut map = serde_json::Map::new();
    for r in rows {
        let code = r.try_get::<String, _>("permission_code").unwrap_or_default();
        if code.is_empty() {
            continue;
        }
        let parent = r
            .try_get::<Option<String>, _>("parent_title")
            .ok()
            .flatten()
            .unwrap_or_else(|| "其他".into());
        let mut child = r.try_get::<String, _>("child_title").unwrap_or_default();
        let planned = r.try_get::<i64, _>("planned").unwrap_or(0) == 1;
        if planned && !child.contains("规划中") {
            child = format!("{}（规划中）", child);
        }
        // 同一权限码多菜单时保留先出现的
        if !map.contains_key(&code) {
            map.insert(
                code,
                serde_json::json!({ "parent": parent, "child": child }),
            );
        }
    }

    // 菜单管理自身的写权限也归到同一二级
    for code in [
        "menu_mgmt:read",
        "menu_mgmt:create",
        "menu_mgmt:update",
        "menu_mgmt:delete",
    ] {
        map.entry(code.to_string()).or_insert(serde_json::json!({
            "parent": "后台管理",
            "child": "菜单管理",
        }));
    }

    Ok(Json(serde_json::json!({ "code": 0, "data": map })))
}

/// GET /api/menus/allowed-paths
async fn list_allowed_paths(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    auth::require_permission(&auth, "menu_mgmt:read")?;
    let _ = state;
    let paths: Vec<&str> = ALLOWED_PATHS.to_vec();
    Ok(Json(serde_json::json!({ "code": 0, "data": paths })))
}

/// GET /api/menus — 含隐藏，树形
async fn list_menus(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    auth::require_permission(&auth, "menu_mgmt:read")?;
    crate::license_routes::require_active_license(&state.db).await?;

    let rows = sqlx::query(
        "SELECT id, parent_id, node_type, title, path, icon, sort_order, visible, planned, \
         permission_code, created_at, updated_at \
         FROM sys_menus ORDER BY sort_order, title",
    )
    .fetch_all(&state.db)
    .await?;

    let tree = build_tree(&rows, false);
    Ok(Json(serde_json::json!({ "code": 0, "data": tree })))
}

/// POST /api/menus
async fn create_menu(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreateMenuRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    auth::require_permission(&auth, "menu_mgmt:create")?;
    crate::license_routes::require_active_license(&state.db).await?;

    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::bad("名称不能为空"));
    }
    let node_type = req.node_type.trim();
    if node_type != "group" && node_type != "item" {
        return Err(AppError::bad("nodeType 只能是 group 或 item"));
    }

    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().naive_utc();

    if node_type == "group" {
        if req.parent_id.as_ref().map(|s| !s.is_empty()).unwrap_or(false) {
            return Err(AppError::bad("一级分组不能指定 parentId"));
        }
        sqlx::query(
            "INSERT INTO sys_menus \
             (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) \
             VALUES (?, NULL, 'group', ?, NULL, ?, ?, ?, 0, NULL, ?, ?)",
        )
        .bind(&id)
        .bind(title)
        .bind(req.icon.as_deref().unwrap_or("Menu"))
        .bind(req.sort_order)
        .bind(if req.visible { 1i64 } else { 0i64 })
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await?;
    } else {
        let parent_id = req
            .parent_id
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::bad("二级菜单必须指定 parentId"))?;

        let parent = sqlx::query(
            "SELECT id, node_type FROM sys_menus WHERE id = ?",
        )
        .bind(parent_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::bad("父级菜单不存在"))?;
        let ptype = parent.try_get::<String, _>("node_type").unwrap_or_default();
        if ptype != "group" {
            return Err(AppError::bad("二级菜单只能挂在一级分组下"));
        }

        let path = req
            .path
            .as_ref()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::bad("二级菜单必须指定 path"))?;
        if !is_allowed_path(path) {
            return Err(AppError::bad(
                "路径不在已有页面白名单内，只能挂到已经做好的页面上",
            ));
        }

        let ptitle = parent_title(&state.db, parent_id).await?;
        let perm = ensure_or_create_permission(
            &state.db,
            title,
            path,
            req.permission_code.as_deref(),
            ptitle.as_deref(),
        )
        .await?;

        sqlx::query(
            "INSERT INTO sys_menus \
             (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) \
             VALUES (?, ?, 'item', ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(parent_id)
        .bind(title)
        .bind(path)
        .bind(req.icon.as_deref().unwrap_or("Document"))
        .bind(req.sort_order)
        .bind(if req.visible { 1i64 } else { 0i64 })
        .bind(if req.planned { 1i64 } else { 0i64 })
        .bind(&perm)
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await?;
    }

    let detail = serde_json::json!({ "id": id, "title": title, "nodeType": node_type });
    let ip = audit::extract_ip(&headers, Some(addr));
    audit::log_async(
        &state.db,
        &auth,
        "create_menu",
        "sys_menus",
        &id,
        Some(&detail),
        &ip,
        "success",
    )
    .await;

    Ok(Json(serde_json::json!({ "code": 0, "data": { "id": id } })))
}

/// PUT /api/menus/:id
async fn update_menu(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateMenuRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    auth::require_permission(&auth, "menu_mgmt:update")?;
    crate::license_routes::require_active_license(&state.db).await?;

    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::bad("名称不能为空"));
    }

    let existing = sqlx::query(
        "SELECT id, parent_id, node_type, path, permission_code FROM sys_menus WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("菜单不存在"))?;

    let node_type = existing
        .try_get::<String, _>("node_type")
        .unwrap_or_default();
    let now = chrono::Utc::now().naive_utc();

    if node_type == "group" {
        sqlx::query(
            "UPDATE sys_menus SET title = ?, icon = COALESCE(?, icon), \
             sort_order = COALESCE(?, sort_order), visible = COALESCE(?, visible), \
             updated_at = ? WHERE id = ?",
        )
        .bind(title)
        .bind(req.icon.as_deref())
        .bind(req.sort_order)
        .bind(req.visible.map(|b| if b { 1i64 } else { 0i64 }))
        .bind(now)
        .bind(&id)
        .execute(&state.db)
        .await?;
    } else {
        let cur_path = existing
            .try_get::<Option<String>, _>("path")
            .ok()
            .flatten()
            .unwrap_or_default();
        let path = req
            .path
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| cur_path.clone());
        if !is_allowed_path(&path) {
            return Err(AppError::bad(
                "路径不在已有页面白名单内，只能挂到已经做好的页面上",
            ));
        }

        // 保护菜单管理自身不被改 path 到别处后丢失入口：允许改名/排序，但 path 锁住
        if PROTECTED_PATHS.contains(&cur_path.as_str()) && path != cur_path {
            return Err(AppError::bad("不能修改「菜单管理」自身的路径"));
        }

        let mut parent_id = existing
            .try_get::<Option<String>, _>("parent_id")
            .ok()
            .flatten();
        if let Some(ref new_pid) = req.parent_id {
            let new_pid = new_pid.trim();
            if !new_pid.is_empty() {
                let parent = sqlx::query("SELECT node_type FROM sys_menus WHERE id = ?")
                    .bind(new_pid)
                    .fetch_optional(&state.db)
                    .await?
                    .ok_or_else(|| AppError::bad("父级菜单不存在"))?;
                if parent.try_get::<String, _>("node_type").unwrap_or_default() != "group" {
                    return Err(AppError::bad("二级菜单只能挂在一级分组下"));
                }
                parent_id = Some(new_pid.to_string());
            }
        }

        let mut perm_code = req
            .permission_code
            .as_ref()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if let Some(ref code) = perm_code {
            ensure_permission_exists(&state.db, code).await?;
        } else {
            // 保留原权限码
            perm_code = existing
                .try_get::<Option<String>, _>("permission_code")
                .ok()
                .flatten();
        }

        sqlx::query(
            "UPDATE sys_menus SET title = ?, path = ?, icon = COALESCE(?, icon), \
             sort_order = COALESCE(?, sort_order), visible = COALESCE(?, visible), \
             planned = COALESCE(?, planned), permission_code = ?, parent_id = ?, \
             updated_at = ? WHERE id = ?",
        )
        .bind(title)
        .bind(&path)
        .bind(req.icon.as_deref())
        .bind(req.sort_order)
        .bind(req.visible.map(|b| if b { 1i64 } else { 0i64 }))
        .bind(req.planned.map(|b| if b { 1i64 } else { 0i64 }))
        .bind(perm_code.as_deref())
        .bind(parent_id.as_deref())
        .bind(now)
        .bind(&id)
        .execute(&state.db)
        .await?;
    }

    let detail = serde_json::json!({ "id": id, "title": title });
    let ip = audit::extract_ip(&headers, Some(addr));
    audit::log_async(
        &state.db,
        &auth,
        "update_menu",
        "sys_menus",
        &id,
        Some(&detail),
        &ip,
        "success",
    )
    .await;

    Ok(Json(serde_json::json!({ "code": 0, "data": { "id": id } })))
}

/// DELETE /api/menus/:id
async fn delete_menu(
    State(state): State<Arc<AppState>>,
    auth: auth::AuthUser,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    auth::require_permission(&auth, "menu_mgmt:delete")?;
    crate::license_routes::require_active_license(&state.db).await?;

    let existing = sqlx::query(
        "SELECT id, node_type, path, title FROM sys_menus WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("菜单不存在"))?;

    let node_type = existing
        .try_get::<String, _>("node_type")
        .unwrap_or_default();
    let path = existing
        .try_get::<Option<String>, _>("path")
        .ok()
        .flatten()
        .unwrap_or_default();
    let title = existing.try_get::<String, _>("title").unwrap_or_default();

    if PROTECTED_PATHS.contains(&path.as_str()) || title == "菜单管理" {
        return Err(AppError::bad("不能删除「菜单管理」自身"));
    }

    if node_type == "group" {
        let child = sqlx::query("SELECT id FROM sys_menus WHERE parent_id = ? LIMIT 1")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?;
        if child.is_some() {
            return Err(AppError::bad("该一级分组下还有子菜单，请先删除子菜单"));
        }
    }

    sqlx::query("DELETE FROM sys_menus WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;

    let detail = serde_json::json!({ "id": id, "title": title });
    let ip = audit::extract_ip(&headers, Some(addr));
    audit::log_async(
        &state.db,
        &auth,
        "delete_menu",
        "sys_menus",
        &id,
        Some(&detail),
        &ip,
        "success",
    )
    .await;

    Ok(Json(serde_json::json!({ "code": 0, "data": { "id": id } })))
}
