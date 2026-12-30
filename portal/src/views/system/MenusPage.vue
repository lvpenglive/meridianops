<template>
  <div class="menus-page">
    <el-card shadow="never">
      <template #header>
        <div class="card-header">
          <span>菜单管理</span>
          <div class="header-actions">
            <el-button v-permission="'menu_mgmt:create'" type="primary" :icon="Plus" size="small" @click="openDialog('group')">
              新增一级分组
            </el-button>
            <el-button v-permission="'menu_mgmt:create'" type="primary" plain :icon="Plus" size="small" @click="openDialog('item')">
              新增二级菜单
            </el-button>
          </div>
        </div>
      </template>

      <el-table
        :data="flatRows"
        v-loading="loading"
        row-key="id"
        stripe
        size="small"
        default-expand-all
        :tree-props="{ children: 'children', hasChildren: 'hasChildren' }"
      >
        <el-table-column label="名称" min-width="200">
          <template #default="{ row }">
            <el-icon v-if="row.icon" style="margin-right: 6px; vertical-align: middle">
              <component :is="row.icon" />
            </el-icon>
            <span>{{ row.title }}</span>
            <el-tag v-if="row.nodeType === 'group'" size="small" type="info" style="margin-left: 8px">分组</el-tag>
            <el-tag v-if="row.planned" size="small" type="warning" style="margin-left: 8px">规划中</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="path" label="路径" min-width="160">
          <template #default="{ row }">
            {{ row.path || '—' }}
          </template>
        </el-table-column>
        <el-table-column prop="permissionCode" label="绑定权限" min-width="160">
          <template #default="{ row }">
            <span class="perm-code">{{ row.permissionCode || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="sortOrder" label="排序" width="70" />
        <el-table-column label="显示" width="80">
          <template #default="{ row }">
            <el-tag :type="row.visible ? 'success' : 'info'" size="small">
              {{ row.visible ? '显示' : '隐藏' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="130" align="center" fixed="right">
          <template #default="{ row }">
            <el-button v-permission="'menu_mgmt:update'" size="small" link type="primary" @click="openDialog(row.nodeType, row)">
              编辑
            </el-button>
            <el-button
              v-permission="'menu_mgmt:delete'"
              size="small"
              link
              type="danger"
              :disabled="isProtected(row)"
              @click="handleDelete(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog v-model="dialogVisible" width="520px" @closed="resetForm">
      <template #header>{{ editing ? '编辑菜单' : (form.nodeType === 'group' ? '新增一级分组' : '新增二级菜单') }}</template>
      <el-form :model="form" label-width="100px">
        <el-form-item v-if="form.nodeType === 'item'" label="所属分组" required>
          <el-select v-model="form.parentId" placeholder="选择一级分组" style="width: 100%" :disabled="!!editing && isProtected(editing)">
            <el-option v-for="g in groupOptions" :key="g.id" :label="g.title" :value="g.id" />
          </el-select>
        </el-form-item>
        <el-form-item label="名称" required>
          <el-input v-model="form.title" placeholder="菜单显示名称" />
        </el-form-item>
        <el-form-item label="图标">
          <el-select v-model="form.icon" filterable allow-create default-first-option placeholder="Element Plus 图标名" style="width: 100%">
            <el-option v-for="ic in iconOptions" :key="ic" :label="ic" :value="ic" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="form.nodeType === 'item'" label="路径" required>
          <el-select
            v-model="form.path"
            filterable
            placeholder="选择已有页面路由"
            style="width: 100%"
            :disabled="!!editing && isProtected(editing)"
          >
            <el-option v-for="p in allowedPaths" :key="p" :label="p" :value="p" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="form.nodeType === 'item'" label="绑定权限">
          <el-input
            v-model="form.permissionCode"
            placeholder="留空则自动生成查看权限"
            :disabled="!!editing && isProtected(editing)"
          />
        </el-form-item>
        <el-form-item label="排序">
          <el-input-number v-model="form.sortOrder" :min="0" />
        </el-form-item>
        <el-form-item label="侧栏显示">
          <el-switch v-model="form.visible" />
        </el-form-item>
        <el-form-item v-if="form.nodeType === 'item'" label="规划中">
          <el-switch v-model="form.planned" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleSubmit">确定</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import {
  listMenus,
  listAllowedPaths,
  createMenu,
  updateMenu,
  deleteMenu,
  type MenuNode,
} from '../../api/menus'

const loading = ref(false)
const submitting = ref(false)
const tree = ref<MenuNode[]>([])
const allowedPaths = ref<string[]>([])
const dialogVisible = ref(false)
const editing = ref<MenuNode | null>(null)

const form = ref({
  nodeType: 'item' as 'group' | 'item',
  parentId: '' as string,
  title: '',
  path: '',
  icon: 'Document',
  sortOrder: 0,
  visible: true,
  planned: false,
  permissionCode: '',
})

const iconOptions = [
  'HomeFilled', 'DataAnalysis', 'Platform', 'Bell', 'Monitor', 'Operation', 'User',
  'TrendCharts', 'Notebook', 'Money', 'Connection', 'Files', 'Link', 'Share', 'Promotion',
  'Box', 'Coin', 'Setting', 'BellFilled', 'Message', 'UserFilled', 'Tickets', 'Document',
  'Cpu', 'List', 'SetUp', 'Key', 'Collection', 'Tools', 'OfficeBuilding', 'Menu',
]

const flatRows = computed(() => tree.value)

const groupOptions = computed(() =>
  tree.value.filter((n) => n.nodeType === 'group'),
)

function isProtected(row: MenuNode | null | undefined): boolean {
  if (!row) return false
  return row.path === '/system/menus' || row.title === '菜单管理'
}

async function loadMenus() {
  loading.value = true
  try {
    tree.value = await listMenus()
  } catch {
    // 拦截器已提示
  } finally {
    loading.value = false
  }
}

async function loadPaths() {
  try {
    allowedPaths.value = await listAllowedPaths()
  } catch {
    // ignore
  }
}

function openDialog(nodeType: string, row?: MenuNode) {
  if (row) {
    editing.value = row
    form.value = {
      nodeType: (row.nodeType === 'group' ? 'group' : 'item'),
      parentId: row.parentId || '',
      title: row.title,
      path: row.path || '',
      icon: row.icon || 'Document',
      sortOrder: row.sortOrder,
      visible: row.visible,
      planned: row.planned,
      permissionCode: row.permissionCode || '',
    }
  } else {
    editing.value = null
    form.value = {
      nodeType: nodeType === 'group' ? 'group' : 'item',
      parentId: groupOptions.value[0]?.id || '',
      title: '',
      path: '',
      icon: nodeType === 'group' ? 'Menu' : 'Document',
      sortOrder: 0,
      visible: true,
      planned: false,
      permissionCode: '',
    }
  }
  dialogVisible.value = true
}

function resetForm() {
  editing.value = null
}

async function handleSubmit() {
  if (!form.value.title.trim()) {
    ElMessage.warning('请填写名称')
    return
  }
  if (form.value.nodeType === 'item') {
    if (!form.value.parentId) {
      ElMessage.warning('请选择所属分组')
      return
    }
    if (!form.value.path) {
      ElMessage.warning('请选择路径')
      return
    }
  }
  submitting.value = true
  try {
    if (editing.value) {
      await updateMenu(editing.value.id, {
        title: form.value.title.trim(),
        path: form.value.nodeType === 'item' ? form.value.path : undefined,
        icon: form.value.icon,
        sortOrder: form.value.sortOrder,
        visible: form.value.visible,
        planned: form.value.nodeType === 'item' ? form.value.planned : undefined,
        permissionCode: form.value.nodeType === 'item' ? (form.value.permissionCode.trim() || undefined) : undefined,
        parentId: form.value.nodeType === 'item' ? form.value.parentId : undefined,
      })
      ElMessage.success('已保存')
    } else if (form.value.nodeType === 'group') {
      await createMenu({
        nodeType: 'group',
        title: form.value.title.trim(),
        icon: form.value.icon,
        sortOrder: form.value.sortOrder,
        visible: form.value.visible,
      })
      ElMessage.success('已创建分组')
    } else {
      await createMenu({
        nodeType: 'item',
        parentId: form.value.parentId,
        title: form.value.title.trim(),
        path: form.value.path,
        icon: form.value.icon,
        sortOrder: form.value.sortOrder,
        visible: form.value.visible,
        planned: form.value.planned,
        permissionCode: form.value.permissionCode.trim() || undefined,
      })
      ElMessage.success('已创建菜单')
    }
    dialogVisible.value = false
    await loadMenus()
  } catch {
    // 拦截器已提示
  } finally {
    submitting.value = false
  }
}

async function handleDelete(row: MenuNode) {
  if (isProtected(row)) {
    ElMessage.warning('不能删除「菜单管理」自身')
    return
  }
  try {
    await ElMessageBox.confirm(`确定删除「${row.title}」吗？`, '提示', { type: 'warning' })
    await deleteMenu(row.id)
    ElMessage.success('已删除')
    await loadMenus()
  } catch {
    // 取消或失败
  }
}

onMounted(() => {
  loadMenus()
  loadPaths()
})
</script>

<style scoped>
.menus-page {
  padding: 0;
}
.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.header-actions {
  display: flex;
  gap: 8px;
}
.perm-code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 12px;
  color: #606266;
}
</style>
