<template>
  <div class="sla-page">
    <div class="page-header">
      <div class="page-title">
        <el-icon><TrendCharts /></el-icon>
        <span>可用性 SLA</span>
        <span class="page-sub">
          A 口径：Agent 不可达折算停机；B 口径：≥{{ meta?.degradedMinSeverity ?? 3 }} 级未恢复告警折算降级
        </span>
      </div>
      <div class="header-actions">
        <el-button :icon="Refresh" :loading="loading" @click="loadAll">刷新</el-button>
        <el-button :icon="Download" :loading="exporting" @click="exportReport">导出 Excel</el-button>
      </div>
    </div>

    <div class="filter-bar">
      <el-select
        v-model="instanceCode"
        placeholder="全部实例"
        clearable
        style="width: 200px"
        @change="reload"
      >
        <el-option v-for="item in instances" :key="item.code" :label="item.name" :value="item.code" />
      </el-select>
      <el-date-picker
        v-model="range"
        type="daterange"
        value-format="YYYY-MM-DD"
        range-separator="至"
        start-placeholder="开始日期"
        end-placeholder="结束日期"
        :shortcuts="shortcuts"
        style="width: 260px"
        @change="reload"
      />
      <el-input
        v-model="hostname"
        placeholder="主机名"
        clearable
        style="width: 180px"
        @keyup.enter="reload"
        @clear="reload"
      />
      <el-button type="primary" @click="reload">查询</el-button>
      <span v-if="rangeText" class="range-hint">统计区间 {{ rangeText }}</span>
    </div>

    <el-alert
      v-if="meta && !meta.enabled"
      class="banner"
      type="warning"
      show-icon
      :closable="false"
      title="SLA 采样未启用（monitor_sla.enabled = false），只有历史已落库数据"
    />

    <el-row :gutter="12" class="stat-row">
      <el-col :span="6">
        <el-card shadow="never" class="stat-card">
          <div class="stat-label">纳入统计主机</div>
          <div class="stat-value">{{ totals.hosts }}<span class="stat-unit">台</span></div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="never" class="stat-card">
          <div class="stat-label">可用率（A 口径）</div>
          <div class="stat-value" :class="ratioClass(totals.uptime)">{{ ratioText(totals.uptime) }}</div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="never" class="stat-card">
          <div class="stat-label">业务可用率（B 口径）</div>
          <div class="stat-value" :class="ratioClass(totals.bizUptime)">{{ ratioText(totals.bizUptime) }}</div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="never" class="stat-card">
          <div class="stat-label">累计停机 / 降级</div>
          <div class="stat-value small">{{ fmtDuration(totals.down) }} / {{ fmtDuration(totals.degraded) }}</div>
        </el-card>
      </el-col>
    </el-row>

    <el-card shadow="never">
      <el-tabs v-model="tab">
        <el-tab-pane label="按主机汇总" name="summary">
          <el-table
            :data="summaryRows"
            size="small"
            v-loading="loading"
            max-height="520"
            :default-sort="{ prop: 'uptimeRatio', order: 'ascending' }"
          >
            <el-table-column prop="hostname" label="主机" min-width="150" show-overflow-tooltip />
            <el-table-column label="实例" width="130" show-overflow-tooltip>
              <template #default="{ row }">{{ instanceName(row.instanceCode) }}</template>
            </el-table-column>
            <el-table-column prop="days" label="天数" width="80" align="right" />
            <el-table-column label="覆盖时长" width="120" align="right">
              <template #default="{ row }">{{ fmtDuration(row.totalSeconds) }}</template>
            </el-table-column>
            <el-table-column label="停机" width="120" align="right" sortable prop="downSeconds">
              <template #default="{ row }">
                <span :class="{ danger: row.downSeconds > 0 }">{{ fmtDuration(row.downSeconds) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="可用率 A" width="170" sortable prop="uptimeRatio">
              <template #default="{ row }">
                <div class="ratio-cell">
                  <el-progress
                    :percentage="ratioPercent(row.uptimeRatio)"
                    :stroke-width="6"
                    :show-text="false"
                    :color="ratioColor(row.uptimeRatio)"
                  />
                  <span :class="['ratio-text', ratioClass(row.uptimeRatio)]">{{ ratioText(row.uptimeRatio) }}</span>
                </div>
              </template>
            </el-table-column>
            <el-table-column label="降级" width="120" align="right" sortable prop="degradedSeconds">
              <template #default="{ row }">
                <span :class="{ warn: row.degradedSeconds > 0 }">{{ fmtDuration(row.degradedSeconds) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="业务可用率 B" width="150" sortable prop="bizUptimeRatio">
              <template #default="{ row }">
                <span :class="ratioClass(row.bizUptimeRatio)">{{ ratioText(row.bizUptimeRatio) }}</span>
              </template>
            </el-table-column>
            <el-table-column prop="downEvents" label="停机次数" width="90" align="right" />
            <el-table-column prop="degradedEvents" label="降级次数" width="90" align="right" />
            <template #empty>
              <el-empty :image-size="64" description="暂无采样数据" />
            </template>
          </el-table>
          <div class="table-hint">
            数据由 Gateway 每 {{ meta?.intervalSecs ?? 60 }} 秒采样累加；Zabbix 历史有保留期，故不可回溯部署前的日期。
          </div>
        </el-tab-pane>

        <el-tab-pane label="按日明细" name="daily">
          <el-table :data="dailyRows" size="small" v-loading="loading" max-height="520">
            <el-table-column prop="statDate" label="日期" width="110" />
            <el-table-column prop="hostname" label="主机" min-width="150" show-overflow-tooltip />
            <el-table-column label="实例" width="130" show-overflow-tooltip>
              <template #default="{ row }">{{ instanceName(row.instanceCode) }}</template>
            </el-table-column>
            <el-table-column label="覆盖时长" width="120" align="right">
              <template #default="{ row }">{{ fmtDuration(row.totalSeconds) }}</template>
            </el-table-column>
            <el-table-column label="停机" width="120" align="right">
              <template #default="{ row }">
                <span :class="{ danger: row.downSeconds > 0 }">{{ fmtDuration(row.downSeconds) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="可用率 A" width="110" align="right">
              <template #default="{ row }">
                <span :class="ratioClass(row.uptimeRatio)">{{ ratioText(row.uptimeRatio) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="降级" width="120" align="right">
              <template #default="{ row }">
                <span :class="{ warn: row.degradedSeconds > 0 }">{{ fmtDuration(row.degradedSeconds) }}</span>
              </template>
            </el-table-column>
            <el-table-column label="业务可用率 B" width="120" align="right">
              <template #default="{ row }">
                <span :class="ratioClass(row.bizUptimeRatio)">{{ ratioText(row.bizUptimeRatio) }}</span>
              </template>
            </el-table-column>
            <el-table-column prop="downEvents" label="停机次数" width="90" align="right" />
            <el-table-column prop="degradedEvents" label="降级次数" width="90" align="right" />
            <template #empty>
              <el-empty :image-size="64" description="暂无采样数据" />
            </template>
          </el-table>
          <el-pagination
            class="pager"
            layout="total, sizes, prev, pager, next"
            :total="dailyTotal"
            :page-size="dailyPageSize"
            :current-page="dailyPage"
            :page-sizes="[20, 50, 100, 200]"
            @current-change="onPageChange"
            @size-change="onPageSizeChange"
          />
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { Download, Refresh, TrendCharts } from '@element-plus/icons-vue'
import {
  listInstances,
  slaDaily,
  slaSummary,
  type MonitorInstance,
  type SlaDailyItem,
  type SlaMeta,
  type SlaSummaryItem,
} from '../../api/monitor'
import { exportSheetsToExcel } from '../../utils/export'

const EXPORT_PAGE_SIZE = 500
const EXPORT_MAX_PAGES = 40

const instances = ref<MonitorInstance[]>([])
const instanceCode = ref('')
const hostname = ref('')
const range = ref<[string, string] | null>(defaultRange())
const tab = ref<'summary' | 'daily'>('summary')
const loading = ref(false)
const exporting = ref(false)
const meta = ref<SlaMeta | null>(null)
const rangeText = ref('')

const summaryRows = ref<SlaSummaryItem[]>([])
const dailyRows = ref<SlaDailyItem[]>([])
const dailyTotal = ref(0)
const dailyPage = ref(1)
const dailyPageSize = ref(50)

const shortcuts = [
  { text: '近 7 天', value: () => dayRange(7) },
  { text: '近 30 天', value: () => dayRange(30) },
  { text: '近 90 天', value: () => dayRange(90) },
  { text: '本月', value: () => monthRange() },
]

const totals = computed(() => {
  let total = 0
  let down = 0
  let degraded = 0
  for (const row of summaryRows.value) {
    total += row.totalSeconds
    down += row.downSeconds
    degraded += row.degradedSeconds
  }
  return {
    hosts: summaryRows.value.length,
    down,
    degraded,
    uptime: total > 0 ? ((total - down) / total) * 100 : null,
    bizUptime: total > 0 ? ((total - down - degraded) / total) * 100 : null,
  }
})

function toDateStr(d: Date): string {
  const y = d.getFullYear()
  const m = String(d.getMonth() + 1).padStart(2, '0')
  const day = String(d.getDate()).padStart(2, '0')
  return `${y}-${m}-${day}`
}

function dayRange(days: number): [Date, Date] {
  const end = new Date()
  const start = new Date()
  start.setDate(start.getDate() - (days - 1))
  return [start, end]
}

function monthRange(): [Date, Date] {
  const now = new Date()
  return [new Date(now.getFullYear(), now.getMonth(), 1), now]
}

function defaultRange(): [string, string] {
  const [start, end] = dayRange(30)
  return [toDateStr(start), toDateStr(end)]
}

function queryParams() {
  const [from, to] = range.value || ['', '']
  return {
    from: from || undefined,
    to: to || undefined,
    instanceCode: instanceCode.value || undefined,
    hostname: hostname.value.trim() || undefined,
  }
}

function fmtDuration(sec: number | null | undefined): string {
  if (!sec || sec <= 0) return '-'
  const d = Math.floor(sec / 86400)
  const h = Math.floor((sec % 86400) / 3600)
  const m = Math.floor((sec % 3600) / 60)
  const s = sec % 60
  const parts: string[] = []
  if (d) parts.push(`${d}天`)
  if (h) parts.push(`${h}小时`)
  if (m) parts.push(`${m}分`)
  if (!d && !h && s) parts.push(`${s}秒`)
  return parts.join('') || '0秒'
}

function ratioText(v: number | null | undefined): string {
  if (v === null || v === undefined) return '-'
  return `${v.toFixed(3)}%`
}

function ratioPercent(v: number | null | undefined): number {
  if (v === null || v === undefined) return 0
  return Math.min(100, Math.max(0, v))
}

function ratioColor(v: number | null | undefined): string {
  if (v === null || v === undefined) return '#c0c4cc'
  if (v >= 99.9) return '#67c23a'
  if (v >= 99) return '#409eff'
  if (v >= 95) return '#e6a23c'
  return '#f56c6c'
}

function ratioClass(v: number | null | undefined): string {
  if (v === null || v === undefined) return 'muted'
  if (v >= 99.9) return 'good'
  if (v >= 99) return 'normal'
  if (v >= 95) return 'warn'
  return 'danger'
}

function instanceName(code: string): string {
  const hit = instances.value.find((i) => i.code === code)
  return hit?.name || code
}

async function loadSummary() {
  const res = await slaSummary(queryParams())
  summaryRows.value = res.items || []
  meta.value = res.meta
  rangeText.value = res.from && res.to ? `${res.from} ~ ${res.to}` : ''
}

async function loadDaily() {
  const res = await slaDaily({
    ...queryParams(),
    page: dailyPage.value,
    pageSize: dailyPageSize.value,
  })
  dailyRows.value = res.items || []
  dailyTotal.value = res.total || 0
  meta.value = res.meta
}

async function loadAll() {
  loading.value = true
  try {
    await Promise.all([loadSummary(), loadDaily()])
  } catch {
    // 请求层已统一提示
  } finally {
    loading.value = false
  }
}

function reload() {
  dailyPage.value = 1
  void loadAll()
}

function onPageChange(page: number) {
  dailyPage.value = page
  void loadDaily()
}

function onPageSizeChange(size: number) {
  dailyPageSize.value = size
  dailyPage.value = 1
  void loadDaily()
}

async function fetchAllDaily(): Promise<SlaDailyItem[]> {
  const params = queryParams()
  const out: SlaDailyItem[] = []
  for (let page = 1; page <= EXPORT_MAX_PAGES; page++) {
    const res = await slaDaily({ ...params, page, pageSize: EXPORT_PAGE_SIZE })
    out.push(...(res.items || []))
    if (out.length >= (res.total || 0) || !res.items?.length) break
  }
  return out
}

async function exportReport() {
  if (!summaryRows.value.length && !dailyRows.value.length) {
    ElMessage.warning('当前筛选无数据，无法导出')
    return
  }
  exporting.value = true
  try {
    const summarySheet = summaryRows.value.map((row) => ({
      主机名: row.hostname,
      实例: instanceName(row.instanceCode),
      统计天数: row.days,
      统计区间: `${row.firstDate} ~ ${row.lastDate}`,
      覆盖时长: fmtDuration(row.totalSeconds),
      停机时长: fmtDuration(row.downSeconds),
      '可用率A(%)': row.uptimeRatio ?? '',
      降级时长: fmtDuration(row.degradedSeconds),
      '业务可用率B(%)': row.bizUptimeRatio ?? '',
      停机次数: row.downEvents,
      降级次数: row.degradedEvents,
    }))
    const dailySheet = (await fetchAllDaily()).map((row) => ({
      日期: row.statDate,
      主机名: row.hostname,
      实例: instanceName(row.instanceCode),
      覆盖时长: fmtDuration(row.totalSeconds),
      停机时长: fmtDuration(row.downSeconds),
      '可用率A(%)': row.uptimeRatio ?? '',
      降级时长: fmtDuration(row.degradedSeconds),
      '业务可用率B(%)': row.bizUptimeRatio ?? '',
      停机次数: row.downEvents,
      降级次数: row.degradedEvents,
    }))
    const [from, to] = range.value || ['', '']
    await exportSheetsToExcel(
      [
        {
          name: '主机汇总',
          rows: summarySheet,
          headers: ['主机名', '实例', '统计天数', '统计区间', '覆盖时长', '停机时长', '可用率A(%)', '降级时长', '业务可用率B(%)', '停机次数', '降级次数'],
        },
        {
          name: '日明细',
          rows: dailySheet,
          headers: ['日期', '主机名', '实例', '覆盖时长', '停机时长', '可用率A(%)', '降级时长', '业务可用率B(%)', '停机次数', '降级次数'],
        },
      ],
      `主机可用性SLA_${from}_${to}`,
    )
    ElMessage.success('已导出')
  } catch {
    // 请求层已统一提示
  } finally {
    exporting.value = false
  }
}

onMounted(async () => {
  try {
    instances.value = await listInstances()
  } catch {
    // 实例列表失败不阻塞报表
  }
  await loadAll()
})
</script>

<style scoped>
.sla-page {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}
.page-title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  font-size: 18px;
  font-weight: 600;
  color: #303133;
}
.page-sub {
  font-size: 12px;
  font-weight: normal;
  color: #909399;
}
.header-actions {
  display: flex;
  gap: 8px;
}
.filter-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.range-hint {
  font-size: 12px;
  color: #909399;
}
.banner {
  margin-bottom: 0;
}
.stat-row {
  margin-bottom: 0;
}
.stat-card {
  border-radius: 6px;
}
.stat-label {
  font-size: 12px;
  color: #909399;
  margin-bottom: 6px;
}
.stat-value {
  font-size: 22px;
  font-weight: 600;
  color: #303133;
}
.stat-value.small {
  font-size: 16px;
}
.stat-unit {
  font-size: 12px;
  font-weight: normal;
  color: #909399;
  margin-left: 4px;
}
.ratio-cell {
  display: flex;
  align-items: center;
  gap: 8px;
}
.ratio-cell :deep(.el-progress) {
  flex: 1;
  min-width: 60px;
}
.ratio-text {
  font-variant-numeric: tabular-nums;
  font-size: 12px;
}
.good {
  color: #67c23a;
}
.normal {
  color: #409eff;
}
.warn {
  color: #e6a23c;
}
.danger {
  color: #f56c6c;
}
.muted {
  color: #c0c4cc;
}
.table-hint {
  margin-top: 8px;
  font-size: 12px;
  color: #909399;
}
.pager {
  margin-top: 10px;
  justify-content: flex-end;
}
</style>
