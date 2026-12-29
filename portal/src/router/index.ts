import { createRouter, createWebHistory } from 'vue-router'
import MainLayout from '../layout/MainLayout.vue'
import { useUserStore } from '../stores/user'

const routes = [
  {
    path: '/login',
    name: 'Login',
    component: () => import('../views/login/LoginPage.vue'),
    meta: { requiresAuth: false }
  },
  {
    path: '/',
    component: MainLayout,
    redirect: '/dashboard',
    children: [
      {
        path: 'dashboard',
        name: 'Dashboard',
        component: () => import('../views/dashboard/DashboardPage.vue'),
        meta: { title: '个人工作台', icon: 'HomeFilled' }
      },
      {
        path: 'overview',
        name: 'Overview',
        component: () => import('../views/overview/OverviewPage.vue'),
        meta: { title: '态势中心', icon: 'Monitor', permission: 'overview:read' }
      },
      {
        path: 'assets',
        name: 'Assets',
        component: () => import('../views/assets/AssetsPage.vue'),
        meta: { title: '资产管理', icon: 'Service', permission: 'asset:read' }
      },
      {
        path: 'assets/:id',
        name: 'AssetDetail',
        component: () => import('../views/assets/AssetDetailPage.vue'),
        meta: { title: '资产详情', icon: 'Service', permission: 'asset:read' }
      },
      {
        path: 'cmdb/models',
        name: 'CiModels',
        component: () => import('../views/cmdb/ModelsPage.vue'),
        meta: { title: 'CI 模型', icon: 'Files', permission: 'ci_model:read' }
      },
      {
        path: 'cmdb/relation-types',
        name: 'CiRelationTypes',
        component: () => import('../views/cmdb/RelationTypesPage.vue'),
        meta: { title: '关系类型', icon: 'Connection', permission: 'relation_type:read' }
      },
      {
        path: 'topology',
        name: 'Topology',
        component: () => import('../views/topology/TopologyPage.vue'),
        meta: { title: '拓扑视图', icon: 'Share', permission: 'topology:read' }
      },
      {
        path: 'sync-sources',
        name: 'SyncSources',
        component: () => import('../views/sync/SyncSourcesPage.vue'),
        meta: { title: '数据源同步', icon: 'Connection', permission: 'sync_source:read' }
      },
      {
        path: 'containers',
        name: 'Containers',
        component: () => import('../views/containers/ContainersPage.vue'),
        meta: { title: '容器管理', icon: 'Box', permission: 'container:read' }
      },
      {
        path: 'database',
        name: 'Database',
        component: () => import('../views/database/DatabasePage.vue'),
        meta: { title: 'DB数据库', icon: 'Coin', permission: 'database:read' }
      },
      {
        path: 'alerts',
        name: 'Alerts',
        component: () => import('../views/alerts/AlertsPage.vue'),
        meta: { title: '告警中心', icon: 'BellFilled', permission: 'alert:read' }
      },
      {
        path: 'alerts/screen',
        name: 'AlertsScreen',
        component: () => import('../views/alerts/AlertsScreen.vue'),
        meta: { title: '告警大屏', icon: 'Monitor', fullscreen: true, permission: 'alert_screen:read' }
      },
      {
        path: 'notification/channels',
        name: 'NotificationChannels',
        component: () => import('../views/notification/ChannelsPage.vue'),
        meta: { title: '通知通道', icon: 'Message', permission: 'notification:read' }
      },
      {
        path: 'notification/rules',
        redirect: '/notification/sms-strategies',
      },
      {
        path: 'notification/sms-strategies',
        name: 'SmsStrategies',
        component: () => import('../views/notification/SmsStrategyPage.vue'),
        meta: { title: '通知策略', icon: 'BellFilled', permission: 'sms_strategy:read' }
      },
      {
        path: 'notification/alert-groups',
        name: 'AlertGroups',
        component: () => import('../views/notification/AlertGroupsPage.vue'),
        meta: { title: '告警组维护', icon: 'UserFilled', permission: 'alert_group:read' }
      },
      {
        path: 'notification/logs',
        name: 'NotificationLogs',
        component: () => import('../views/notification/LogsPage.vue'),
        meta: { title: '通知发送日志', icon: 'Tickets', permission: 'notification_log:read' }
      },
      {
        path: 'logs',
        name: 'Logs',
        component: () => import('../views/logs/LogsPage.vue'),
        meta: { title: '日志中心', icon: 'Document', permission: 'log:read' }
      },
      {
        path: 'monitor',
        name: 'Monitor',
        component: () => import('../views/monitor/MonitorPage.vue'),
        meta: { title: '主机名册', icon: 'Monitor', permission: 'monitor:read' }
      },
      {
        path: 'monitor/scheme',
        redirect: '/monitor'
      },
      {
        path: 'monitor/agents',
        name: 'MonitorAgents',
        component: () => import('../views/monitor/AgentManagePage.vue'),
        meta: { title: '代理管理', icon: 'Cpu', permission: 'agent_mgmt:read' }
      },
      {
        path: 'monitor/install',
        name: 'MonitorInstall',
        component: () => import('../views/monitor/InstallPage.vue'),
        meta: { title: '安装 Agent', icon: 'Download', permission: 'monitor:agent' }
      },
      {
        path: 'monitor/agent-packages',
        name: 'MonitorAgentPackages',
        component: () => import('../views/monitor/AgentPackagesPage.vue'),
        meta: { title: '部署配置', icon: 'Box', permission: 'monitor:agent' }
      },
      {
        path: 'monitor/templates',
        name: 'MonitorTemplates',
        component: () => import('../views/monitor/TemplatesPage.vue'),
        meta: { title: '模板库', icon: 'Files', permission: 'template_lib:read' }
      },
      {
        path: 'monitor/templates/:id',
        name: 'MonitorTemplateDesigner',
        component: () => import('../views/monitor/TemplateDesigner.vue'),
        meta: { title: '模板设计', icon: 'EditPen', permission: 'monitor:read' }
      },
      {
        path: 'monitor/sla',
        name: 'MonitorSla',
        component: () => import('../views/monitor/SlaPage.vue'),
        meta: { title: '可用性 SLA', icon: 'TrendCharts', permission: 'monitor:sla' }
      },
      {
        path: 'config',
        name: 'Config',
        component: () => import('../views/config/ConfigPage.vue'),
        meta: { title: '配置中心', icon: 'Setting', permission: 'config:read' }
      },
      {
        path: 'cost',
        name: 'Cost',
        component: () => import('../views/cost/CostPage.vue'),
        meta: { title: '费用中心', icon: 'Money', permission: 'cost:read' }
      },
      {
        path: 'aiops',
        name: 'AIOps',
        component: () => import('../views/aiops/AIOpsPage.vue'),
        meta: { title: 'AIOps运维', icon: 'Cpu', permission: 'aiops:read' }
      },
      {
        path: 'jobs',
        name: 'Jobs',
        component: () => import('../views/jobs/JobsPage.vue'),
        meta: { title: '作业中心', icon: 'Operation', permission: 'job:read' }
      },
      {
        path: 'ops-tools',
        name: 'OpsTools',
        component: () => import('../views/ops-tools/OpsToolsPage.vue'),
        meta: { title: '运维工具', icon: 'SetUp', permission: 'ops_tool:read' }
      },
      {
        path: 'tickets',
        name: 'Tickets',
        component: () => import('../views/tickets/TicketsPage.vue'),
        meta: { title: '工单系统', icon: 'Tickets', permission: 'ticket:read' }
      },
      {
        path: 'tickets/stats',
        name: 'TicketStats',
        component: () => import('../views/tickets/TicketStatsPage.vue'),
        meta: { title: '工单统计', icon: 'DataAnalysis', permission: 'ticket_stats:read' }
      },
      {
        path: 'tickets/:id',
        name: 'TicketDetail',
        component: () => import('../views/tickets/TicketDetailPage.vue'),
        meta: { title: '工单详情', permission: 'ticket:read' }
      },
      {
        path: 'workflows',
        name: 'Workflows',
        component: () => import('../views/workflows/WorkflowTemplatesPage.vue'),
        meta: { title: '流程模板', icon: 'Share', permission: 'workflow:read' }
      },
      {
        path: 'knowledge',
        name: 'Knowledge',
        component: () => import('../views/knowledge/KnowledgePage.vue'),
        meta: { title: '知识库', icon: 'Collection', permission: 'knowledge:read' }
      },
      {
        path: 'audit',
        name: 'Audit',
        component: () => import('../views/audit/AuditPage.vue'),
        meta: { title: '审计中心', icon: 'Notebook', permission: 'audit:read' }
      },
      {
        path: 'report',
        name: 'ReportIndex',
        component: () => import('../views/report/ReportIndexPage.vue'),
        meta: { title: '报表中心', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/login-security',
        name: 'ReportLoginSecurity',
        component: () => import('../views/report/LoginSecurityReport.vue'),
        meta: { title: '登录安全分析', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/sensitive-ops',
        name: 'ReportSensitiveOps',
        component: () => import('../views/report/SensitiveOpsReport.vue'),
        meta: { title: '敏感操作审计', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/compliance-health',
        name: 'ReportComplianceHealth',
        component: () => import('../views/report/ComplianceHealthReport.vue'),
        meta: { title: '合规健康度', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/asset-category',
        name: 'ReportAssetCategory',
        component: () => import('../views/report/AssetCategoryReport.vue'),
        meta: { title: '资产分类统计', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/job-trend',
        name: 'ReportJobTrend',
        component: () => import('../views/report/JobRunTrendReport.vue'),
        meta: { title: '作业执行趋势', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/job-summary',
        name: 'ReportJobSummary',
        component: () => import('../views/report/JobDefSummaryReport.vue'),
        meta: { title: '作业执行统计', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/knowledge-stats',
        name: 'ReportKnowledgeStats',
        component: () => import('../views/report/KnowledgeCategoryReport.vue'),
        meta: { title: '知识库分类统计', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'report/audit-trend',
        name: 'ReportAuditTrend',
        component: () => import('../views/report/AuditTrendReport.vue'),
        meta: { title: '审计操作趋势', icon: 'TrendCharts', permission: 'report:read' }
      },
      {
        path: 'system/users',
        name: 'SystemUsers',
        component: () => import('../views/system/UsersPage.vue'),
        meta: { title: '用户管理', icon: 'User', permission: 'user:read' }
      },
      {
        path: 'system/roles',
        name: 'SystemRoles',
        component: () => import('../views/system/RolesPage.vue'),
        meta: { title: '角色管理', icon: 'UserFilled', permission: 'role:read' }
      },
      {
        path: 'system/departments',
        name: 'SystemDepartments',
        component: () => import('../views/system/DepartmentsPage.vue'),
        meta: { title: '部门管理', icon: 'OfficeBuilding', permission: 'dept:read' }
      },
      {
        path: 'profile',
        name: 'Profile',
        component: () => import('../views/system/ProfilePage.vue'),
        meta: { title: '个人中心', icon: 'User', requiresAuth: true }
      },
      {
        path: 'system',
        name: 'System',
        component: () => import('../views/system/SystemPage.vue'),
        meta: { title: '系统设置', icon: 'Tools', permission: 'system:read' }
      },
      {
        path: 'system/components',
        name: 'SystemComponents',
        component: () => import('../views/system/ComponentsPage.vue'),
        meta: { title: '组件状态', icon: 'Monitor', permission: 'component_status:read' }
      },
      {
        path: 'system/settings',
        redirect: '/system',
      },
      {
        path: 'system/api-tokens',
        name: 'SystemApiTokens',
        component: () => import('../views/system/ApiTokensPage.vue'),
        meta: { title: 'API 令牌', icon: 'Key', permission: 'api_token:read' }
      },
      {
        path: 'system/dict',
        name: 'SystemDict',
        component: () => import('../views/system/DictPage.vue'),
        meta: { title: '字典管理', icon: 'Collection', permission: 'dict:read' }
      },
      {
        path: 'system/menus',
        name: 'SystemMenus',
        component: () => import('../views/system/MenusPage.vue'),
        meta: { title: '菜单管理', icon: 'Menu', permission: 'menu_mgmt:read' }
      },
      {
        path: 'system/license',
        name: 'SystemLicense',
        component: () => import('../views/system/LicensePage.vue'),
        meta: { title: '授权管理', icon: 'Key', permission: 'license_mgmt:read' }
      },
      {
        path: 'system/credentials',
        name: 'SystemCredentials',
        component: () => import('../views/system/CredentialsPage.vue'),
        meta: { title: 'SSH 凭据', icon: 'Key', permission: 'credential:read' }
      }
    ]
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes
})

router.beforeEach((to, _from, next) => {
  const userStore = useUserStore()
  // 已登录访问 /login，重定向首页
  if (to.path === '/login') {
    if (userStore.isAuthenticated) {
      // 密码过期用户访问 /login 也跳改密页
      next(userStore.passwordExpired ? '/profile?forceChange=1' : '/dashboard')
    } else {
      next()
    }
    return
  }
  // requiresAuth !== false 的路由需要登录
  if (to.meta.requiresAuth !== false && !userStore.isAuthenticated) {
    next({ path: '/login', query: { redirect: to.fullPath } })
    return
  }
  // 密码过期强制：已登录但密码过期，除 /profile 外全部拦截到改密页
  if (userStore.isAuthenticated && userStore.passwordExpired && to.path !== '/profile') {
    next('/profile?forceChange=1')
    return
  }
  // 路由级权限校验：meta.permission 存在时检查是否拥有该权限码
  const perm = to.meta.permission as string | undefined
  if (perm && userStore.isAuthenticated && !userStore.hasPermission(perm)) {
    next('/dashboard')
    return
  }
  // 产品授权过期拦截：除登录/个人中心/授权管理外，其余页面跳转授权管理页
  // （仅当用户为管理员 system:read 时；普通用户允许浏览但请求会被 402 拦截）
  if (
    userStore.isAuthenticated &&
    userStore.licenseExpired &&
    !['/login', '/profile', '/system/license'].includes(to.path) &&
    userStore.hasPermission('system:read')
  ) {
    next('/system/license')
    return
  }
  next()
})

export default router
