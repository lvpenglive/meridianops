import request from './request'

export interface MenuNode {
  id: string
  parentId: string | null
  nodeType: 'group' | 'item' | string
  title: string
  path: string | null
  icon: string | null
  sortOrder: number
  visible: boolean
  planned: boolean
  permissionCode: string | null
  createdAt?: string
  updatedAt?: string
  children?: MenuNode[]
}

export interface PermMenuMapping {
  parent: string
  child: string
}

export interface CreateMenuRequest {
  parentId?: string | null
  nodeType: 'group' | 'item'
  title: string
  path?: string
  icon?: string
  sortOrder?: number
  visible?: boolean
  planned?: boolean
  permissionCode?: string
}

export interface UpdateMenuRequest {
  title: string
  path?: string
  icon?: string
  sortOrder?: number
  visible?: boolean
  planned?: boolean
  permissionCode?: string
  parentId?: string
}

export function fetchSidebarMenus(): Promise<MenuNode[]> {
  return request.get('/menus/sidebar')
}

export function fetchMenuPermissionMap(): Promise<Record<string, PermMenuMapping>> {
  return request.get('/menus/permission-map')
}

export function listMenus(): Promise<MenuNode[]> {
  return request.get('/menus')
}

export function listAllowedPaths(): Promise<string[]> {
  return request.get('/menus/allowed-paths')
}

export function createMenu(data: CreateMenuRequest): Promise<{ id: string }> {
  return request.post('/menus', data)
}

export function updateMenu(id: string, data: UpdateMenuRequest): Promise<{ id: string }> {
  return request.put(`/menus/${id}`, data)
}

export function deleteMenu(id: string): Promise<{ id: string }> {
  return request.delete(`/menus/${id}`)
}
