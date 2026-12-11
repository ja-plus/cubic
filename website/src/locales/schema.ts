import type zh from './zh'

/**
 * Chinese is the source language of the site, exactly as it is for the app's own interface.
 * Every other locale file is typed against this shape, so a missing or renamed key is a
 * type error rather than a silent runtime fallback.
 */
export type MessageSchema = typeof zh

export type LocaleCode = 'zh' | 'en' | 'ja' | 'ko' | 'de' | 'fr' | 'pt' | 'ru'

declare module 'vue-i18n' {
  // Teaches `useI18n()` and `$t` the site vocabulary, so a typo in a key fails the build.
  interface DefineLocaleMessage extends MessageSchema {}
}
