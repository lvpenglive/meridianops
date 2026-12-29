-- 角色权限分配补齐全部二级菜单（含规划中）
-- 原先没有独立权限、或和其他菜单共用权限的二级菜单，各加一个菜单可见性权限。
-- UUID 段：00000000-…-416 ~ 430（412~415 已被菜单可见性权限占用）

SET @now = UTC_TIMESTAMP();

INSERT IGNORE INTO permissions (id, code, name, module, description, created_at) VALUES
('00000000-0000-0000-0000-000000000416', 'dashboard:read',         '查看个人工作台', '个人工作台',         '打开个人工作台菜单', @now),
('00000000-0000-0000-0000-000000000417', 'cost:read',              '查看费用中心',   '费用中心（规划中）', '打开费用中心菜单（规划中）', @now),
('00000000-0000-0000-0000-000000000418', 'ci_model:read',          '查看 CI 模型',   'CI 模型',           '打开 CI 模型菜单', @now),
('00000000-0000-0000-0000-000000000419', 'relation_type:read',     '查看关系类型',   '关系类型',           '打开关系类型菜单', @now),
('00000000-0000-0000-0000-000000000420', 'topology:read',          '查看拓扑视图',   '拓扑视图',           '打开拓扑视图菜单', @now),
('00000000-0000-0000-0000-000000000421', 'sync_source:read',       '查看数据源同步', '数据源同步',         '打开数据源同步菜单', @now),
('00000000-0000-0000-0000-000000000422', 'container:read',         '查看容器管理',   '容器管理（规划中）', '打开容器管理菜单（规划中）', @now),
('00000000-0000-0000-0000-000000000423', 'database:read',          '查看 DB数据库',  'DB数据库（规划中）', '打开 DB数据库菜单（规划中）', @now),
('00000000-0000-0000-0000-000000000424', 'config:read',            '查看配置中心',   '配置中心（规划中）', '打开配置中心菜单（规划中）', @now),
('00000000-0000-0000-0000-000000000425', 'agent_mgmt:read',        '查看代理管理',   '代理管理',           '打开主机监控下的代理管理菜单', @now),
('00000000-0000-0000-0000-000000000426', 'template_lib:read',      '查看模板库',     '模板库',             '打开主机监控下的模板库菜单', @now),
('00000000-0000-0000-0000-000000000427', 'ticket_stats:read',      '查看工单统计',   '工单统计',           '打开工单统计菜单', @now),
('00000000-0000-0000-0000-000000000428', 'component_status:read',  '查看组件状态',   '组件状态',           '打开组件状态菜单', @now),
('00000000-0000-0000-0000-000000000429', 'api_token:read',         '查看 API 令牌',  'API 令牌',           '打开 API 令牌菜单', @now),
('00000000-0000-0000-0000-000000000430', 'license_mgmt:read',      '查看授权管理',   '授权管理',           '打开授权管理菜单', @now);

-- 原先人人可见（无权限码）的菜单：所有已有角色都补上，避免升级后菜单消失
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.code IN (
  'dashboard:read', 'cost:read', 'container:read', 'database:read', 'config:read'
);

-- 原先共用 asset:read 的二级菜单：已有资产查看权限的角色补上
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT rp.role_id, p.id
FROM role_permissions rp
JOIN permissions src ON src.id = rp.permission_id AND src.code = 'asset:read'
JOIN permissions p ON p.code IN (
  'ci_model:read', 'relation_type:read', 'topology:read', 'sync_source:read'
);

-- 原先共用 monitor:read 的代理管理、模板库
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT rp.role_id, p.id
FROM role_permissions rp
JOIN permissions src ON src.id = rp.permission_id AND src.code = 'monitor:read'
JOIN permissions p ON p.code IN ('agent_mgmt:read', 'template_lib:read');

-- 原先共用 ticket:read 的工单统计
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT rp.role_id, p.id
FROM role_permissions rp
JOIN permissions src ON src.id = rp.permission_id AND src.code = 'ticket:read'
JOIN permissions p ON p.code = 'ticket_stats:read';

-- 原先共用 system:read 的组件状态、API 令牌、授权管理
INSERT IGNORE INTO role_permissions (role_id, permission_id)
SELECT rp.role_id, p.id
FROM role_permissions rp
JOIN permissions src ON src.id = rp.permission_id AND src.code = 'system:read'
JOIN permissions p ON p.code IN (
  'component_status:read', 'api_token:read', 'license_mgmt:read'
);
