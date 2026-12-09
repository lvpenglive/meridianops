-- 门户品牌展示名（浏览器标题 / 登录页 / 侧栏），可在系统设置中修改
INSERT INTO system_settings (setting_key, setting_value, description, updated_at, updated_by) VALUES
(
    'site_name',
    'MeridianOps',
    '系统显示名称（浏览器标题、登录页、侧栏）',
    UTC_TIMESTAMP(),
    'system'
),
(
    'site_subtitle',
    '一体化运维管理平台',
    '系统副标题（登录页、浏览器标题后缀）',
    UTC_TIMESTAMP(),
    'system'
)
ON DUPLICATE KEY UPDATE
    description = VALUES(description);
