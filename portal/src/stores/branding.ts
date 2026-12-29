import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { getBranding } from '../api/system'

const DEFAULT_NAME = 'MeridianOps'
const DEFAULT_SUBTITLE = '一体化运维管理平台'

export const useBrandingStore = defineStore('branding', () => {
  const siteName = ref(DEFAULT_NAME)
  const siteSubtitle = ref(DEFAULT_SUBTITLE)
  const loaded = ref(false)

  const documentTitle = computed(() => {
    const name = siteName.value.trim() || DEFAULT_NAME
    const sub = siteSubtitle.value.trim()
    return sub ? `${name} ${sub}` : name
  })

  /** 侧栏折叠时的单字标识 */
  const shortMark = computed(() => {
    const name = siteName.value.trim() || DEFAULT_NAME
    return Array.from(name)[0] || 'M'
  })

  function applyDocumentTitle() {
    if (typeof document !== 'undefined') {
      document.title = documentTitle.value
    }
  }

  async function load() {
    try {
      const data = await getBranding()
      if (data?.siteName?.trim()) siteName.value = data.siteName.trim()
      if (data?.siteSubtitle !== undefined) {
        siteSubtitle.value = (data.siteSubtitle || '').trim()
      }
    } catch {
      // 网关未就绪时保留默认名
    } finally {
      loaded.value = true
      applyDocumentTitle()
    }
  }

  function applyLocal(name: string, subtitle: string) {
    siteName.value = name.trim() || DEFAULT_NAME
    siteSubtitle.value = subtitle.trim()
    applyDocumentTitle()
  }

  return {
    siteName,
    siteSubtitle,
    loaded,
    documentTitle,
    shortMark,
    load,
    applyLocal,
    applyDocumentTitle,
  }
})
