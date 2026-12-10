-- ============================================================
-- 2026-12-10: 菜单管理（侧栏菜单入库 + 后台可维护）
-- ============================================================

SET @now = UTC_TIMESTAMP();

-- ---- 菜单管理权限（仅 admin）----
INSERT IGNORE INTO permissions (id, code, name, module, description, created_at) VALUES
('00000000-0000-0000-0000-000000000431', 'menu_mgmt:read',   '查看菜单管理', '菜单管理', '打开菜单管理并查看菜单树', @now),
('00000000-0000-0000-0000-000000000432', 'menu_mgmt:create', '创建菜单',     '菜单管理', '新建一级分组或二级菜单',   @now),
('00000000-0000-0000-0000-000000000433', 'menu_mgmt:update', '编辑菜单',     '菜单管理', '修改菜单名称/排序/显示等', @now),
('00000000-0000-0000-0000-000000000434', 'menu_mgmt:delete', '删除菜单',     '菜单管理', '删除菜单项或空分组',       @now);

INSERT IGNORE INTO role_permissions (role_id, permission_id) VALUES
('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000431'),
('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000432'),
('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000433'),
('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000434');

-- ---- 菜单表 ----
CREATE TABLE IF NOT EXISTS sys_menus (
    id               CHAR(36)      NOT NULL COMMENT '菜单 ID (UUID)',
    parent_id        CHAR(36)      NULL     COMMENT '父菜单 ID，一级分组为 NULL',
    node_type        VARCHAR(16)   NOT NULL COMMENT 'group=一级分组 item=二级菜单',
    title            VARCHAR(128)  NOT NULL COMMENT '显示名称',
    path             VARCHAR(256)  NULL     COMMENT '路由路径（仅 item）',
    icon             VARCHAR(64)   NULL     COMMENT 'Element Plus 图标名',
    sort_order       INT           NOT NULL DEFAULT 0 COMMENT '同级排序，越小越靠前',
    visible          TINYINT(1)    NOT NULL DEFAULT 1 COMMENT '1=侧栏显示 0=隐藏',
    planned          TINYINT(1)    NOT NULL DEFAULT 0 COMMENT '1=规划中',
    permission_code  VARCHAR(128)  NULL     COMMENT '绑定的权限码（侧栏可见性）',
    created_at       DATETIME(3)   NOT NULL,
    updated_at       DATETIME(3)   NOT NULL,
    PRIMARY KEY (id),
    KEY idx_menus_parent_sort (parent_id, sort_order),
    KEY idx_menus_perm (permission_code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='侧栏菜单';

-- ---- 一级分组 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000001', NULL, 'group', '工作台',   NULL, 'HomeFilled',   1, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000002', NULL, 'group', '运营分析', NULL, 'DataAnalysis', 2, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000003', NULL, 'group', '资产管理', NULL, 'Platform',     3, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000004', NULL, 'group', '监控告警', NULL, 'Bell',         4, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000005', NULL, 'group', '主机监控', NULL, 'Monitor',      5, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000006', NULL, 'group', '运维流程', NULL, 'Operation',    6, 1, 0, NULL, @now, @now),
('a0000000-0000-0000-0000-000000000007', NULL, 'group', '后台管理', NULL, 'User',         7, 1, 0, NULL, @now, @now);

-- ---- 二级：工作台 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000101', 'a0000000-0000-0000-0000-000000000001', 'item', '个人工作台', '/dashboard', 'HomeFilled', 1, 1, 0, 'dashboard:read', @now, @now);

-- ---- 二级：运营分析 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000111', 'a0000000-0000-0000-0000-000000000002', 'item', '态势中心', '/overview', 'Monitor',     1, 1, 0, 'overview:read', @now, @now),
('a0000000-0000-0000-0000-000000000112', 'a0000000-0000-0000-0000-000000000002', 'item', '报表中心', '/report',   'TrendCharts', 2, 1, 0, 'report:read',   @now, @now),
('a0000000-0000-0000-0000-000000000113', 'a0000000-0000-0000-0000-000000000002', 'item', '审计中心', '/audit',    'Notebook',    3, 1, 0, 'audit:read',    @now, @now),
('a0000000-0000-0000-0000-000000000114', 'a0000000-0000-0000-0000-000000000002', 'item', '费用中心', '/cost',     'Money',       4, 1, 1, 'cost:read',     @now, @now);

-- ---- 二级：资产管理 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000121', 'a0000000-0000-0000-0000-000000000003', 'item', '资产清单',   '/assets',              'Connection', 1, 1, 0, 'asset:read',         @now, @now),
('a0000000-0000-0000-0000-000000000122', 'a0000000-0000-0000-0000-000000000003', 'item', 'CI 模型',    '/cmdb/models',         'Files',      2, 1, 0, 'ci_model:read',      @now, @now),
('a0000000-0000-0000-0000-000000000123', 'a0000000-0000-0000-0000-000000000003', 'item', '关系类型',   '/cmdb/relation-types', 'Link',       3, 1, 0, 'relation_type:read', @now, @now),
('a0000000-0000-0000-0000-000000000124', 'a0000000-0000-0000-0000-000000000003', 'item', '拓扑视图',   '/topology',            'Share',      4, 1, 0, 'topology:read',      @now, @now),
('a0000000-0000-0000-0000-000000000125', 'a0000000-0000-0000-0000-000000000003', 'item', '数据源同步', '/sync-sources',        'Promotion', 5, 1, 0, 'sync_source:read',   @now, @now),
('a0000000-0000-0000-0000-000000000126', 'a0000000-0000-0000-0000-000000000003', 'item', '容器管理',   '/containers',          'Box',        6, 1, 1, 'container:read',     @now, @now),
('a0000000-0000-0000-0000-000000000127', 'a0000000-0000-0000-0000-000000000003', 'item', 'DB数据库',   '/database',            'Coin',       7, 1, 1, 'database:read',      @now, @now),
('a0000000-0000-0000-0000-000000000128', 'a0000000-0000-0000-0000-000000000003', 'item', '配置中心',   '/config',              'Setting',    8, 1, 1, 'config:read',        @now, @now);

-- ---- 二级：监控告警 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000131', 'a0000000-0000-0000-0000-000000000004', 'item', '告警中心',     '/alerts',                     'BellFilled', 1, 1, 0, 'alert:read',            @now, @now),
('a0000000-0000-0000-0000-000000000132', 'a0000000-0000-0000-0000-000000000004', 'item', '告警大屏',     '/alerts/screen',              'Monitor',    2, 1, 0, 'alert_screen:read',     @now, @now),
('a0000000-0000-0000-0000-000000000133', 'a0000000-0000-0000-0000-000000000004', 'item', '通知通道',     '/notification/channels',      'Message',    3, 1, 0, 'notification:read',     @now, @now),
('a0000000-0000-0000-0000-000000000134', 'a0000000-0000-0000-0000-000000000004', 'item', '通知策略',     '/notification/sms-strategies', 'BellFilled', 4, 1, 0, 'sms_strategy:read',     @now, @now),
('a0000000-0000-0000-0000-000000000135', 'a0000000-0000-0000-0000-000000000004', 'item', '告警组维护',   '/notification/alert-groups',  'UserFilled', 5, 1, 0, 'alert_group:read',      @now, @now),
('a0000000-0000-0000-0000-000000000136', 'a0000000-0000-0000-0000-000000000004', 'item', '通知发送日志', '/notification/logs',          'Tickets',    6, 1, 0, 'notification_log:read', @now, @now),
('a0000000-0000-0000-0000-000000000137', 'a0000000-0000-0000-0000-000000000004', 'item', '日志中心',     '/logs',                       'Document',   7, 1, 0, 'log:read',              @now, @now),
('a0000000-0000-0000-0000-000000000138', 'a0000000-0000-0000-0000-000000000004', 'item', 'AIOps运维',    '/aiops',                      'Cpu',        8, 1, 0, 'aiops:read',            @now, @now);

-- ---- 二级：主机监控 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000141', 'a0000000-0000-0000-0000-000000000005', 'item', '主机名册', '/monitor',               'Monitor', 1, 1, 0, 'monitor:read',      @now, @now),
('a0000000-0000-0000-0000-000000000142', 'a0000000-0000-0000-0000-000000000005', 'item', '代理管理', '/monitor/agents',        'Cpu',     2, 1, 0, 'agent_mgmt:read',   @now, @now),
('a0000000-0000-0000-0000-000000000143', 'a0000000-0000-0000-0000-000000000005', 'item', '模板库',   '/monitor/templates',     'Files',   3, 1, 0, 'template_lib:read', @now, @now),
('a0000000-0000-0000-0000-000000000144', 'a0000000-0000-0000-0000-000000000005', 'item', '部署配置', '/monitor/agent-packages','Box',     4, 1, 0, 'monitor:agent',     @now, @now);

-- ---- 二级：运维流程 ----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000151', 'a0000000-0000-0000-0000-000000000006', 'item', '作业中心', '/jobs',               'List',         1, 1, 0, 'job:read',          @now, @now),
('a0000000-0000-0000-0000-000000000152', 'a0000000-0000-0000-0000-000000000006', 'item', '运维工具', '/ops-tools',          'SetUp',        2, 1, 0, 'ops_tool:read',     @now, @now),
('a0000000-0000-0000-0000-000000000153', 'a0000000-0000-0000-0000-000000000006', 'item', 'SSH 凭据', '/system/credentials', 'Key',          3, 1, 0, 'credential:read',   @now, @now),
('a0000000-0000-0000-0000-000000000154', 'a0000000-0000-0000-0000-000000000006', 'item', '工单系统', '/tickets',            'Tickets',      4, 1, 0, 'ticket:read',       @now, @now),
('a0000000-0000-0000-0000-000000000155', 'a0000000-0000-0000-0000-000000000006', 'item', '工单统计', '/tickets/stats',      'DataAnalysis', 5, 1, 0, 'ticket_stats:read', @now, @now),
('a0000000-0000-0000-0000-000000000156', 'a0000000-0000-0000-0000-000000000006', 'item', '流程模板', '/workflows',          'Share',        6, 1, 0, 'workflow:read',     @now, @now),
('a0000000-0000-0000-0000-000000000157', 'a0000000-0000-0000-0000-000000000006', 'item', '知识库',   '/knowledge',          'Collection',   7, 1, 0, 'knowledge:read',    @now, @now);

-- ---- 二级：后台管理（含菜单管理）----
INSERT INTO sys_menus (id, parent_id, node_type, title, path, icon, sort_order, visible, planned, permission_code, created_at, updated_at) VALUES
('a0000000-0000-0000-0000-000000000161', 'a0000000-0000-0000-0000-000000000007', 'item', '用户管理', '/system/users',       'User',          1, 1, 0, 'user:read',             @now, @now),
('a0000000-0000-0000-0000-000000000162', 'a0000000-0000-0000-0000-000000000007', 'item', '角色管理', '/system/roles',       'UserFilled',    2, 1, 0, 'role:read',             @now, @now),
('a0000000-0000-0000-0000-000000000163', 'a0000000-0000-0000-0000-000000000007', 'item', '部门管理', '/system/departments', 'OfficeBuilding',3, 1, 0, 'dept:read',             @now, @now),
('a0000000-0000-0000-0000-000000000164', 'a0000000-0000-0000-0000-000000000007', 'item', '系统设置', '/system',             'Tools',         4, 1, 0, 'system:read',           @now, @now),
('a0000000-0000-0000-0000-000000000165', 'a0000000-0000-0000-0000-000000000007', 'item', '组件状态', '/system/components',  'Monitor',       5, 1, 0, 'component_status:read', @now, @now),
('a0000000-0000-0000-0000-000000000166', 'a0000000-0000-0000-0000-000000000007', 'item', 'API 令牌', '/system/api-tokens',  'Key',           6, 1, 0, 'api_token:read',        @now, @now),
('a0000000-0000-0000-0000-000000000167', 'a0000000-0000-0000-0000-000000000007', 'item', '字典管理', '/system/dict',        'Collection',    7, 1, 0, 'dict:read',             @now, @now),
('a0000000-0000-0000-0000-000000000168', 'a0000000-0000-0000-0000-000000000007', 'item', '授权管理', '/system/license',     'Key',           8, 1, 0, 'license_mgmt:read',     @now, @now),
('a0000000-0000-0000-0000-000000000169', 'a0000000-0000-0000-0000-000000000007', 'item', '菜单管理', '/system/menus',       'Menu',          9, 1, 0, 'menu_mgmt:read',        @now, @now);
