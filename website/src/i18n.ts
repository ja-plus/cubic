import { createI18n } from 'vue-i18n'

import type { LocaleCode, MessageSchema } from './locales/schema'

export type { LocaleCode }

/**
 * The eight languages the app itself ships, in the order its Settings lists them. The labels
 * are native names, so switching never needs a translation.
 */
export const LOCALES: ReadonlyArray<{ code: LocaleCode; label: string }> = [
  { code: 'zh', label: '简体中文' },
  { code: 'en', label: 'English' },
  { code: 'ja', label: '日本語' },
  { code: 'ko', label: '한국어' },
  { code: 'de', label: 'Deutsch' },
  { code: 'fr', label: 'Français' },
  { code: 'pt', label: 'Português' },
  { code: 'ru', label: 'Русский' },
]

const STORAGE_KEY = 'cubic-site-locale'

export function isLocale(value: string | null): value is LocaleCode {
  return value !== null && LOCALES.some((locale) => locale.code === value)
}

/** `?lang=` wins so a link can carry a language; then a saved choice; then the browser. */
export function detectLocale(): LocaleCode {
  const fromQuery = new URLSearchParams(window.location.search).get('lang')
  if (isLocale(fromQuery)) return fromQuery

  try {
    const saved = window.localStorage.getItem(STORAGE_KEY)
    if (isLocale(saved)) return saved
  } catch {
    // Private browsing can throw on storage access; the browser language still applies.
  }

  for (const candidate of window.navigator.languages ?? []) {
    const base = candidate.toLowerCase().split('-')[0]
    const match = LOCALES.find((locale) => locale.code === base)
    if (match) return match.code
  }
  return 'en'
}

/**
 * Every locale file is typed as the complete `MessageSchema`, so no key can be missing and a
 * fallback chain would only add weight. Each language is therefore its own chunk and the
 * first paint carries the visitor's language alone.
 */
export const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: false,
  missingWarn: false,
  fallbackWarn: false,
  messages: {},
})

const loaders: Record<LocaleCode, () => Promise<{ default: MessageSchema }>> = {
  zh: () => import('./locales/zh'),
  en: () => import('./locales/en'),
  ja: () => import('./locales/ja'),
  ko: () => import('./locales/ko'),
  de: () => import('./locales/de'),
  fr: () => import('./locales/fr'),
  pt: () => import('./locales/pt'),
  ru: () => import('./locales/ru'),
}

const loaded = new Set<LocaleCode>()

/** Fetches a language the first time it is needed, then makes it the active one. */
export async function loadLocale(code: LocaleCode): Promise<void> {
  if (!loaded.has(code)) {
    const { default: messages } = await loaders[code]()
    i18n.global.setLocaleMessage(code, messages)
    loaded.add(code)
  }

  i18n.global.locale.value = code
  document.documentElement.lang = code
  try {
    window.localStorage.setItem(STORAGE_KEY, code)
  } catch {
    // A refused write only means the choice is not remembered on the next visit.
  }
}
