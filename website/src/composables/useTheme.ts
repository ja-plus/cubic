import { onMounted, ref, watch } from 'vue'

const STORAGE_KEY = 'cubic-site-theme'

type Theme = 'light' | 'dark'

function saved(): Theme | null {
  try {
    const value = window.localStorage.getItem(STORAGE_KEY)
    return value === 'light' || value === 'dark' ? value : null
  } catch {
    return null
  }
}

function system(): Theme {
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

/**
 * Follows the system until the visitor picks a theme, then keeps that choice. The
 * attribute lands on <html> so the CSS variables switch before the first paint.
 */
export function useTheme() {
  const theme = ref<Theme>(saved() ?? system())
  const explicit = ref(saved() !== null)

  function apply(value: Theme): void {
    document.documentElement.dataset.theme = value
  }

  function toggle(): void {
    theme.value = theme.value === 'dark' ? 'light' : 'dark'
    explicit.value = true
  }

  watch(theme, (value) => {
    apply(value)
    if (!explicit.value) return
    try {
      window.localStorage.setItem(STORAGE_KEY, value)
    } catch {
      // The choice simply is not remembered across visits.
    }
  })

  onMounted(() => {
    apply(theme.value)
    window
      .matchMedia('(prefers-color-scheme: dark)')
      .addEventListener('change', (event) => {
        if (explicit.value) return
        theme.value = event.matches ? 'dark' : 'light'
      })
  })

  return { theme, toggle }
}
