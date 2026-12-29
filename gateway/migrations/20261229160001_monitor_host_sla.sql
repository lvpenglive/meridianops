-- ============================================================
-- 2026-12-29: 主机可用性 SLA / 停机统计
-- A 口径：agent.ping 不可达（Zabbix 接口可用性 status=2）→ down_seconds → 主机可用率
-- B 口径：指定严重度以上未恢复 problem 持续 → degraded_seconds → 业务可用率
-- Zabbix 侧 history/event 有保留期，无法回溯长周期，故由 Gateway 定时采样累加落库。
-- ============================================================

SET @now = UTC_TIMESTAMP();

-- ---- 权限（UUID 段 450 未被占用）----
INSERT IGNORE INTO permissions (id, code, name, module, description, created_at) VALUES
('00000000-0000-0000-0000-000000000450', 'monitor:sla', '查看可用性 SLA', '主机监控', '查看主机可用率与累计停机统计，并导出报表', @now);

-- admin / operator / viewer：能看主机名册的都能看 SLA
INSERT IGNORE INTO role_permissions (role_id, permission_id) VALUES
('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000450'),
('00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000450'),
('00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000450');

-- 自定义角色：已授 monitor:read 的一并补上
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT rp.role_id, '00000000-0000-0000-0000-000000000450'
FROM role_permissions rp
WHERE rp.permission_id = '00000000-0000-0000-0000-000000000402';

-- ---- 侧栏菜单：主机监控 → 可用性 SLA ----
INSERT IGNORE INTO sys_menus
(id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000145', 'a0000000-0000-0000-0000-000000000005', 'item',
 '可用性 SLA', '/monitor/sla', 'TrendCharts', 5, 1, 0, 'monitor:sla', @now, @now);

-- ---- 日聚合表 ----
CREATE TABLE IF NOT EXISTS monitor_host_availability_daily (
    id               BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    instance_code    VARCHAR(64)     NOT NULL COMMENT 'Zabbix 实例 code',
    host_id          VARCHAR(64)     NOT NULL COMMENT 'Zabbix hostid',
    hostname         VARCHAR(255)    NOT NULL COMMENT '最近一次采样的主机名',
    stat_date        DATE            NOT NULL COMMENT '统计日（本地自然日，UTC+8）',
    total_seconds    INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT '覆盖秒数（采样累加）',
    up_seconds       INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT 'A/B 均正常的秒数',
    down_seconds     INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT 'A 口径停机秒数（Agent 不可达）',
    degraded_seconds INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT 'B 口径降级秒数（有未恢复高危问题）',
    down_events      INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT '当日进入停机次数',
    degraded_events  INT UNSIGNED    NOT NULL DEFAULT 0 COMMENT '当日进入降级次数',
    calc_at          DATETIME(3)     NOT NULL COMMENT '最后一次写入时间（UTC）',
    PRIMARY KEY (id),
    UNIQUE KEY uk_sla_host_date (instance_code, host_id, stat_date),
    KEY idx_sla_date (stat_date)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='主机可用性日聚合（A:Agent 通断 / B:未恢复问题）';
