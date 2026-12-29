<template>
  <el-container class="main-layout">
    <el-aside :width="isCollapse ? '64px' : '220px'" class="sidebar">
      <div class="logo">
        <span v-if="!isCollapse" class="logo-text">{{ branding.siteName }}</span>
        <span v-else class="logo-icon">{{ branding.shortMark }}</span>
      </div>
      <div class="menu-scroll">
        <el-menu
          :default-active="activeMenu"
          :collapse="isCollapse"
          :collapse-transition="false"
          :default-openeds="defaultOpeneds"
          background-color="#001529"
          text-color="#c9d1d9"
          active-text-color="#409EFF"
          router
        >
          <template v-for="g in menuGroups" :key="menuNodeKey(g)">
            <el-menu-item v-if="g.type === 'item'" :index="g.path">
              <el-icon><component :is="g.icon" /></el-icon>
              <template #title>{{ g.planned ? `${g.title}（规划中）` : g.title }}</template>
            </el-menu-item>
            <el-sub-menu v-else :index="g.title">
              <template #title>
                <el-icon><component :is="g.icon" /></el-icon>
                <span>{{ g.title }}</span>
              </template>
              <template v-for="c in g.children" :key="menuNodeKey(c)">
                <el-menu-item v-if="c.type === 'item'" :index="c.path">
                  <el-icon><component :is="c.icon" /></el-icon>
                  <template #title>{{ c.planned ? `${c.title}（规划中）` : c.title }}</template>
                </el-menu-item>
                <el-sub-menu v-else :index="c.title">
                  <template #title>
                    <el-icon><component :is="c.icon" /></el-icon>
                    <span>{{ c.title }}</span>
                  </template>
                  <template v-for="leaf in c.children" :key="menuNodeKey(leaf)">
                    <el-menu-item v-if="leaf.type === 'item'" :index="leaf.path">
                      <el-icon><component :is="leaf.icon" /></el-icon>
                      <template #title>{{ leaf.planned ? `${leaf.title}（规划中）` : leaf.title }}</template>
                    </el-menu-item>
                  </template>
                </el-sub-menu>
              </template>
            </el-sub-menu>
          </template>
        </el-menu>
      </div>
    </el-aside>

    <el-container>
      <el-header class="header">
        <div class="header-left">
          <el-icon class="collapse-btn" @click="toggleCollapse">
            <Fold v-if="!isCollapse" />
            <Expand v-else />
          </el-icon>
          <el-breadcrumb separator="/">
            <el-breadcrumb-item :to="{ path: '/dashboard' }">首页</el-breadcrumb-item>
            <el-breadcrumb-item>{{ currentTitle }}</el-breadcrumb-item>
          </el-breadcrumb>
        </div>

        <div class="header-right">
          <el-input
            v-model="searchQuery"
            placeholder="搜索服务、主机、告警..."
            prefix-icon="Search"
            class="search-input"
          />
          <el-popover
            :visible="notifVisible"
            placement="bottom-end"
            :width="380"
            trigger="click"
            popper-class="notif-popover"
            @show="loadNotifList"
          >
            <template #reference>
              <el-badge :value="unreadCount" :hidden="unreadCount === 0" :max="99" class="alert-badge" @click="toggleNotif">
                <el-icon class="header-icon" :size="20"><Bell /></el-icon>
              </el-badge>
            </template>
            <div class="notif-panel">
              <div class="notif-panel__header">
                <span class="notif-panel__title">消息通知</span>
                <el-button v-if="unreadCount > 0" link type="primary" size="small" @click="markAllRead">全部已读</el-button>
              </div>
              <div v-loading="notifLoading" class="notif-panel__body">
                <div
                  v-for="n in notifList"
                  :key="n.id"
                  :class="['notif-item', { 'notif-item--unread': !n.isRead }]"
                  @click="handleNotifClick(n)"
                >
                  <div class="notif-item__dot" v-if="!n.isRead"></div>
                  <div class="notif-item__content">
                    <div class="notif-item__title">{{ n.title }}</div>
                    <div class="notif-item__desc" v-if="n.content">{{ n.content }}</div>
                    <div class="notif-item__time">{{ formatNotifTime(n.createdAt) }}</div>
                  </div>
                </div>
                <el-empty v-if="notifList.length === 0 && !notifLoading" description="暂无通知" :image-size="60" />
              </div>
            </div>
          </el-popover>
          <el-dropdown @command="handleCommand">
            <span class="user-info">
              <el-avatar :size="32">{{ username.charAt(0).toUpperCase() }}</el-avatar>
              <span class="username">{{ username }}</span>
              <el-icon><ArrowDown /></el-icon>
            </span>
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item command="profile">个人中心</el-dropdown-item>
                <el-dropdown-item command="notifications">通知设置</el-dropdown-item>
                <el-dropdown-item command="logout" divided>退出登录</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </div>
      </el-header>

      <!-- 授权预警横幅 -->
      <div v-if="licenseBannerProps" :class="['license-banner', `license-banner--${licenseBannerProps.level}`]">
        <el-icon><WarningFilled /></el-icon>
        <span class="license-banner-text">{{ licenseBannerProps.text }}</span>
        <el-button
          v-if="userStore.hasPermission('system:read')"
          link
          type="primary"
          size="small"
          @click="router.push('/system/license')"
        >
          前往授权管理
        </el-button>
      </div>

      <el-main class="main-content">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
        <!-- 页脚授权标识 -->
        <div class="license-footer">
          <span>© {{ new Date().getFullYear() }} {{ branding.siteName }}</span>
          <span class="license-footer-divider">·</span>
          <el-tag :type="footerEditionTagType" size="small" effect="plain">{{ footerEditionLabel }}</el-tag>
          <template v-if="userStore.license?.customer">
            <span class="license-footer-divider">·</span>
            <span>{{ userStore.license.customer }}</span>
          </template>
          <template v-if="footerExpiryText">
            <span class="license-footer-divider">·</span>
            <span :class="{ 'license-footer-expired': userStore.license?.isExpired }">
              {{ footerExpiryText }}
            </span>
          </template>
        </div>
      </el-main>
    </el-container>
  </el-container>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useUserStore, PERPETUAL_DAYS } from '../stores/user'
import { useBrandingStore } from '../stores/branding'
import { ElMessageBox, ElMessage } from 'element-plus'
import { WarningFilled } from '@element-plus/icons-vue'
import {
  getUnreadCount,
  getNotifications,
  markRead,
  markAllRead as markAllReadApi,
  type NotificationItem,
} from '../api/notification'
import { fetchSidebarMenus, type MenuNode as ApiMenuNode } from '../api/menus'

const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const branding = useBrandingStore()

const isCollapse = ref(false)
const searchQuery = ref('')
const username = computed(() => userStore.user?.displayName || userStore.user?.username || 'Admin')

// ---- 站内通知 ----
const unreadCount = ref(0)
const notifList = ref<NotificationItem[]>([])
const notifLoading = ref(false)
const notifVisible = ref(false)
let notifTimer: ReturnType<typeof setInterval> | null = null
let sseAbort: AbortController | null = null
let sseConnected = ref(false)

async function loadUnreadCount() {
  try {
    const res = await getUnreadCount()
    unreadCount.value = res.count
  } catch {
    // 忽略
  }
}

async function loadNotifList() {
  notifLoading.value = true
  try {
    const res = await getNotifications({ unreadOnly: false, page: 1, pageSize: 10 })
    notifList.value = res.list
  } catch {
    // 忽略
  } finally {
    notifLoading.value = false
  }
}

function handleSseNotification(raw: string) {
  try {
    const data = JSON.parse(raw) as NotificationItem
    if (!data.isRead) {
      unreadCount.value++
    }
    if (notifVisible.value) {
      notifList.value = [data, ...notifList.value].slice(0, 50)
    }
    ElMessage({
      message: data.title,
      type: 'info',
      duration: 3000,
      offset: 60,
    })
  } catch {
    void loadUnreadCount()
  }
}

function startNotifPolling() {
  if (!notifTimer) {
    notifTimer = setInterval(loadUnreadCount, 30000)
  }
}

/** 建立 SSE 实时通知连接（Authorization 头，不把 token 放进 URL），失败则回退到轮询 */
async function connectSse() {
  const token = localStorage.getItem('meridianops_token')
  if (!token) return

  disconnectSse()
  sseAbort = new AbortController()
  try {
    const res = await fetch('/api/notifications/stream', {
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: 'text/event-stream',
      },
      signal: sseAbort.signal,
    })
    if (!res.ok || !res.body) {
      throw new Error(`sse ${res.status}`)
    }
    sseConnected.value = true
    const reader = res.body.getReader()
    const decoder = new TextDecoder()
    let buf = ''
    while (true) {
      const { done, value } = await reader.read()
      if (done) break
      buf += decoder.decode(value, { stream: true })
      const parts = buf.split('\n\n')
      buf = parts.pop() ?? ''
      for (const part of parts) {
        let event = 'message'
        let data = ''
        for (const line of part.split('\n')) {
          if (line.startsWith('event:')) event = line.slice(6).trim()
          else if (line.startsWith('data:')) data += line.slice(5).trimStart()
        }
        if (event === 'notification' && data) {
          handleSseNotification(data)
        }
      }
    }
    sseConnected.value = false
    startNotifPolling()
  } catch (e) {
    if ((e as { name?: string })?.name === 'AbortError') return
    sseConnected.value = false
    startNotifPolling()
  }
}

function disconnectSse() {
  if (sseAbort) {
    sseAbort.abort()
    sseAbort = null
  }
  sseConnected.value = false
}

function toggleNotif() {
  notifVisible.value = !notifVisible.value
}

async function handleNotifClick(n: NotificationItem) {
  if (!n.isRead) {
    try {
      await markRead(n.id)
      n.isRead = true
      unreadCount.value = Math.max(0, unreadCount.value - 1)
    } catch {
      // 忽略
    }
  }
  notifVisible.value = false
  if (n.link) {
    router.push(n.link)
  }
}

async function markAllRead() {
  try {
    const res = await markAllReadApi()
    unreadCount.value = 0
    notifList.value.forEach((n) => { n.isRead = true })
    void res
  } catch {
    // 忽略
  }
}

function formatNotifTime(s: string): string {
  const d = new Date(s)
  if (isNaN(d.getTime())) return s
  const now = Date.now()
  const diff = now - d.getTime()
  if (diff < 60000) return '刚刚'
  if (diff < 3600000) return `${Math.floor(diff / 60000)} 分钟前`
  if (diff < 86400000) return `${Math.floor(diff / 3600000)} 小时前`
  if (diff < 86400000 * 7) return `${Math.floor(diff / 86400000)} 天前`
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getMonth() + 1}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

// 菜单：一级场景分组；「监控告警」下再挂「主机监控」子组
type MenuItem = { path: string; title: string; icon: string; permission?: string; planned?: boolean }
type MenuNode =
  | ({ type: 'item' } & MenuItem)
  | { type: 'sub'; title: string; icon: string; children: MenuNode[] }
type MenuGroup = MenuNode

function menuNodeKey(n: MenuNode): string {
  return n.type === 'item' ? n.path : `sub:${n.title}`
}

function filterMenuNode(n: MenuNode): MenuNode | null {
  if (n.type === 'item') {
    if (n.permission && !userStore.hasPermission(n.permission)) return null
    return n
  }
  const children = n.children
    .map(filterMenuNode)
    .filter((c): c is MenuNode => c != null)
  if (!children.length) return null
  return { ...n, children }
}

function collectOpeneds(nodes: MenuNode[], out: string[] = []): string[] {
  for (const n of nodes) {
    if (n.type === 'sub') {
      out.push(n.title)
      collectOpeneds(n.children, out)
    }
  }
  return out
}

const allMenuGroups: MenuGroup[] = [
  {
    // 个人工作台可在角色权限里单独授权；路由本身不拦截，保证登录后的兜底落地页还能打开
    type: 'sub', title: '工作台', icon: 'HomeFilled', children: [
      { type: 'item', path: '/dashboard', title: '个人工作台', icon: 'HomeFilled', permission: 'dashboard:read' },
    ]
  },
  {
    type: 'sub', title: '运营分析', icon: 'DataAnalysis', children: [
      { type: 'item', path: '/overview', title: '态势中心', icon: 'Monitor', permission: 'overview:read' },
      { type: 'item', path: '/report', title: '报表中心', icon: 'TrendCharts', permission: 'report:read' },
      { type: 'item', path: '/audit', title: '审计中心', icon: 'Notebook', permission: 'audit:read' },
      { type: 'item', path: '/cost', title: '费用中心', icon: 'Money', planned: true, permission: 'cost:read' },
    ]
  },
  {
    type: 'sub', title: '资产管理', icon: 'Platform', children: [
      { type: 'item', path: '/assets', title: '资产清单', icon: 'Connection', permission: 'asset:read' },
      { type: 'item', path: '/cmdb/models', title: 'CI 模型', icon: 'Files', permission: 'ci_model:read' },
      { type: 'item', path: '/cmdb/relation-types', title: '关系类型', icon: 'Link', permission: 'relation_type:read' },
      { type: 'item', path: '/topology', title: '拓扑视图', icon: 'Share', permission: 'topology:read' },
      { type: 'item', path: '/sync-sources', title: '数据源同步', icon: 'Promotion', permission: 'sync_source:read' },
      { type: 'item', path: '/containers', title: '容器管理', icon: 'Box', planned: true, permission: 'container:read' },
      { type: 'item', path: '/database', title: 'DB数据库', icon: 'Coin', planned: true, permission: 'database:read' },
      { type: 'item', path: '/config', title: '配置中心', icon: 'Setting', planned: true, permission: 'config:read' },
    ]
  },
  {
    type: 'sub', title: '监控告警', icon: 'Bell', children: [
      { type: 'item', path: '/alerts', title: '告警中心', icon: 'BellFilled', permission: 'alert:read' },
      { type: 'item', path: '/alerts/screen', title: '告警大屏', icon: 'Monitor', permission: 'alert_screen:read' },
      { type: 'item', path: '/notification/channels', title: '通知通道', icon: 'Message', permission: 'notification:read' },
      { type: 'item', path: '/notification/sms-strategies', title: '通知策略', icon: 'BellFilled', permission: 'sms_strategy:read' },
      { type: 'item', path: '/notification/alert-groups', title: '告警组维护', icon: 'UserFilled', permission: 'alert_group:read' },
      { type: 'item', path: '/notification/logs', title: '通知发送日志', icon: 'Tickets', permission: 'notification_log:read' },
      { type: 'item', path: '/logs', title: '日志中心', icon: 'Document', permission: 'log:read' },
      { type: 'item', path: '/aiops', title: 'AIOps运维', icon: 'Cpu', permission: 'aiops:read' },
    ]
  },
  {
    type: 'sub', title: '主机监控', icon: 'Monitor', children: [
      { type: 'item', path: '/monitor', title: '主机名册', icon: 'Monitor', permission: 'monitor:read' },
      { type: 'item', path: '/monitor/agents', title: '代理管理', icon: 'Cpu', permission: 'agent_mgmt:read' },
      { type: 'item', path: '/monitor/templates', title: '模板库', icon: 'Files', permission: 'template_lib:read' },
      { type: 'item', path: '/monitor/agent-packages', title: '部署配置', icon: 'Box', permission: 'monitor:agent' },
    ]
  },
  {
    type: 'sub', title: '运维流程', icon: 'Operation', children: [
      { type: 'item', path: '/jobs', title: '作业中心', icon: 'List', permission: 'job:read' },
      { type: 'item', path: '/ops-tools', title: '运维工具', icon: 'SetUp', permission: 'ops_tool:read' },
      { type: 'item', path: '/system/credentials', title: 'SSH 凭据', icon: 'Key', permission: 'credential:read' },
      { type: 'item', path: '/tickets', title: '工单系统', icon: 'Tickets', permission: 'ticket:read' },
      { type: 'item', path: '/tickets/stats', title: '工单统计', icon: 'DataAnalysis', permission: 'ticket_stats:read' },
      { type: 'item', path: '/workflows', title: '流程模板', icon: 'Share', permission: 'workflow:read' },
      { type: 'item', path: '/knowledge', title: '知识库', icon: 'Collection', permission: 'knowledge:read' },
    ]
  },
  {
    type: 'sub', title: '后台管理', icon: 'User', children: [
      { type: 'item', path: '/system/users', title: '用户管理', icon: 'User', permission: 'user:read' },
      { type: 'item', path: '/system/roles', title: '角色管理', icon: 'UserFilled', permission: 'role:read' },
      { type: 'item', path: '/system/departments', title: '部门管理', icon: 'OfficeBuilding', permission: 'dept:read' },
      { type: 'item', path: '/system', title: '系统设置', icon: 'Tools', permission: 'system:read' },
      { type: 'item', path: '/system/components', title: '组件状态', icon: 'Monitor', permission: 'component_status:read' },
      { type: 'item', path: '/system/api-tokens', title: 'API 令牌', icon: 'Key', permission: 'api_token:read' },
      { type: 'item', path: '/system/dict', title: '字典管理', icon: 'Collection', permission: 'dict:read' },
      { type: 'item', path: '/system/license', title: '授权管理', icon: 'Key', permission: 'license_mgmt:read' },
      { type: 'item', path: '/system/menus', title: '菜单管理', icon: 'Menu', permission: 'menu_mgmt:read' },
    ]
  },
]

const remoteMenuGroups = ref<MenuGroup[] | null>(null)

function apiNodeToMenuNode(n: ApiMenuNode): MenuNode | null {
  if (n.nodeType === 'group') {
    const children = (n.children || [])
      .map(apiNodeToMenuNode)
      .filter((c): c is MenuNode => c != null)
    return {
      type: 'sub',
      title: n.title,
      icon: n.icon || 'Menu',
      children,
    }
  }
  if (!n.path) return null
  return {
    type: 'item',
    path: n.path,
    title: n.title,
    icon: n.icon || 'Document',
    permission: n.permissionCode || undefined,
    planned: n.planned || undefined,
  }
}

async function loadSidebarMenus() {
  try {
    const tree = await fetchSidebarMenus()
    const groups = tree
      .map(apiNodeToMenuNode)
      .filter((g): g is MenuGroup => g != null)
    if (groups.length) {
      remoteMenuGroups.value = groups
    }
  } catch {
    // 接口失败时保留写死回退，避免侧栏空白
    remoteMenuGroups.value = null
  }
}

const menuGroups = computed<MenuGroup[]>(() => {
  const source = remoteMenuGroups.value ?? allMenuGroups
  return source
    .map(filterMenuNode)
    .filter((g): g is MenuGroup => g != null)
})

const defaultOpeneds = computed(() => collectOpeneds(menuGroups.value))

const activeMenu = computed(() => route.path)
const currentTitle = computed(() => route.meta.title as string || '')

// ---- 授权信息展示 ----
const footerEditionLabel = computed(() => {
  const v = userStore.license?.edition
  if (v === 'Community') return 'Community 社区版'
  if (v === 'Enterprise') return 'Enterprise 企业版'
  if (v === 'Ultimate') return 'Ultimate 旗舰版'
  return v || '未授权'
})
const footerEditionTagType = computed<'success' | 'warning' | 'info' | 'primary' | 'danger'>(() => {
  const v = userStore.license?.edition
  if (v === 'Ultimate') return 'warning'
  if (v === 'Enterprise') return 'primary'
  if (v === 'Community') return 'info'
  return 'info'
})
const footerExpiryText = computed(() => {
  const lic = userStore.license
  if (!lic) return ''
  if (!lic.expiresAt || lic.daysRemaining >= PERPETUAL_DAYS) return '永久授权'
  if (lic.isExpired) return `授权已于 ${formatDate(lic.expiresAt)} 过期`
  return `授权至 ${formatDate(lic.expiresAt)}（剩余 ${lic.daysRemaining} 天）`
})
function formatDate(s: string): string {
  const d = new Date(s)
  if (isNaN(d.getTime())) return s
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

/** 顶部预警横幅：仅 soon/urgent/expired 显示。none 不展示。 */
const licenseBannerProps = computed<{ level: 'soon' | 'urgent' | 'expired'; text: string } | null>(() => {
  const lic = userStore.license
  if (!lic) return null
  if (lic.isExpired) {
    return {
      level: 'expired',
      text: `产品授权已于 ${formatDate(lic.expiresAt)} 过期，业务功能已暂停。请联系管理员续期。`,
    }
  }
  if (!lic.expiresAt || lic.daysRemaining >= PERPETUAL_DAYS) return null
  if (lic.daysRemaining <= 7) {
    return {
      level: 'urgent',
      text: `授权仅剩 ${lic.daysRemaining} 天到期，请立即联系管理员续期避免业务中断。`,
    }
  }
  if (lic.daysRemaining <= 30) {
    return {
      level: 'soon',
      text: `授权将于 ${lic.daysRemaining} 天后到期，建议提前续期。`,
    }
  }
  return null
})

function toggleCollapse() {
  isCollapse.value = !isCollapse.value
}

onMounted(async () => {
  // 已登录则拉取最新用户信息，覆盖本地缓存（角色/启用状态可能被管理员变更）
  if (userStore.token) {
    try {
      await userStore.fetchMe()
    } catch {
      // 401 等错误由 request 拦截器统一处理
    }
    await loadSidebarMenus()
    // 启动会话 idle 计时（从 localStorage 恢复 sessionTimeoutMinutes）
    userStore.startIdleTimer()
    userStore.updateLastActivity()
    // 拉取未读通知数
    await loadUnreadCount()
    // 尝试建立 SSE 实时连接，失败则回退到 30 秒轮询
    void connectSse()
  }
  // 密码过期强制跳改密页
  if (userStore.passwordExpired && route.path !== '/profile') {
    router.replace('/profile?forceChange=1')
  }
})

onUnmounted(() => {
  if (notifTimer) {
    clearInterval(notifTimer)
    notifTimer = null
  }
  disconnectSse()
})

async function handleCommand(command: string) {
  if (command === 'profile') {
    router.push('/profile')
  } else if (command === 'notifications') {
    router.push('/profile?tab=notifications')
  } else if (command === 'logout') {
    await ElMessageBox.confirm('确定要退出登录吗？', '提示', { type: 'warning' })
    await userStore.logout()
    router.push('/login')
  }
}
</script>

<style scoped>
.main-layout {
  height: 100vh;
}

.sidebar {
  background: #001529;
  transition: width 0.3s;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.logo {
  height: 60px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #002140;
  color: #fff;
  font-size: 18px;
  font-weight: bold;
  white-space: nowrap;
  padding: 0 12px;
  overflow: hidden;
}

.logo-text {
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
}

.logo-icon {
  font-size: 24px;
}

/* 菜单滚动容器：logo 固定在顶部，菜单区域独立纵向滚动 */
.menu-scroll {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
}

/* WebKit 滚动条美化 */
.menu-scroll::-webkit-scrollbar {
  width: 6px;
}
.menu-scroll::-webkit-scrollbar-track {
  background: transparent;
}
.menu-scroll::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.15);
  border-radius: 3px;
}
.menu-scroll::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.3);
}

.sidebar :deep(.el-menu) {
  border-right: none;
}

.sidebar :deep(.el-menu-item) {
  height: 50px;
  line-height: 50px;
}

.header {
  background: #fff;
  border-bottom: 1px solid #e6e6e6;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 20px;
  box-shadow: 0 1px 4px rgba(0, 21, 41, 0.08);
}

.header-left {
  display: flex;
  align-items: center;
  gap: 16px;
}

.collapse-btn {
  font-size: 20px;
  cursor: pointer;
  color: #606266;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 20px;
}

.search-input {
  width: 280px;
}

.alert-badge {
  cursor: pointer;
}

.header-icon {
  color: #606266;
  cursor: pointer;
}

/* ---- 通知面板 ---- */
.notif-panel {
  max-height: 480px;
  display: flex;
  flex-direction: column;
}
.notif-panel__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: 8px;
  border-bottom: 1px solid #ebeef5;
}
.notif-panel__title {
  font-size: 14px;
  font-weight: 600;
  color: #303133;
}
.notif-panel__body {
  overflow-y: auto;
  max-height: 420px;
}
.notif-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 10px 4px;
  cursor: pointer;
  border-bottom: 1px solid #f0f2f5;
  transition: background 0.15s;
}
.notif-item:hover {
  background: #f5f7fa;
}
.notif-item--unread {
  background: #ecf5ff;
}
.notif-item__dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #f56c6c;
  flex-shrink: 0;
  margin-top: 5px;
}
.notif-item__content {
  flex: 1;
  min-width: 0;
}
.notif-item__title {
  font-size: 13px;
  font-weight: 500;
  color: #303133;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.notif-item__desc {
  font-size: 12px;
  color: #909399;
  margin-top: 2px;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.notif-item__time {
  font-size: 11px;
  color: #c0c4cc;
  margin-top: 4px;
}

.user-info {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}

.username {
  font-size: 14px;
  color: #606266;
}

.main-content {
  background: #f0f2f5;
  padding: 16px;
  overflow-y: auto;
}

/* 授权预警横幅 */
.license-banner {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 20px;
  font-size: 13px;
  border-bottom: 1px solid transparent;
}
.license-banner--soon {
  background: #fdf6ec;
  color: #e6a23c;
  border-bottom-color: #f5dab1;
}
.license-banner--urgent,
.license-banner--expired {
  background: #fef0f0;
  color: #f56c6c;
  border-bottom-color: #fbc4c4;
}
.license-banner-text {
  flex: 1;
}

/* 页脚授权标识 */
.license-footer {
  margin-top: 16px;
  padding: 12px 0;
  text-align: center;
  font-size: 12px;
  color: #909399;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}
.license-footer-divider {
  color: #c0c4cc;
}
.license-footer-expired {
  color: #f56c6c;
  font-weight: 500;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
