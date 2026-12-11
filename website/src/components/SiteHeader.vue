<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { LOCALES, loadLocale, type LocaleCode } from '@/i18n'
import { useTheme } from '@/composables/useTheme'
import { links } from '@/site'

const { locale, t } = useI18n()
const { theme, toggle } = useTheme()

/** Public assets are served under the Pages base path, so they are never written as `/…`. */
const iconUrl = `${import.meta.env.BASE_URL}icon.svg`

const navItems = computed(() => [
  { href: '#features', label: t('nav.features') },
  { href: '#screenshots', label: t('nav.screenshots') },
  { href: '#install', label: t('nav.install') },
  { href: '#languages', label: t('nav.languages') },
  { href: '#faq', label: t('nav.faq') },
])

function onLocaleChange(event: Event): void {
  const value = (event.target as HTMLSelectElement).value
  if (LOCALES.some((item) => item.code === value)) {
    void loadLocale(value as LocaleCode)
  }
}
</script>

<template>
  <header class="header">
    <div class="container header__inner">
      <a class="brand" href="#top">
        <img class="brand__icon" :src="iconUrl" alt="" width="32" height="32" />
        <span class="brand__name">Cubic</span>
      </a>

      <nav class="nav" :aria-label="t('nav.features')">
        <a v-for="item in navItems" :key="item.href" class="nav__link" :href="item.href">
          {{ item.label }}
        </a>
      </nav>

      <div class="header__actions">
        <label class="visually-hidden" for="locale-select">{{ t('locale.label') }}</label>
        <select
          id="locale-select"
          class="select"
          :value="locale"
          :aria-label="t('locale.label')"
          @change="onLocaleChange"
        >
          <option v-for="item in LOCALES" :key="item.code" :value="item.code">
            {{ item.label }}
          </option>
        </select>

        <button
          class="icon-button"
          type="button"
          :aria-label="t('theme.toggle')"
          :title="t('theme.toggle')"
          @click="toggle"
        >
          <svg v-if="theme === 'dark'" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
            <circle cx="12" cy="12" r="4.2" fill="currentColor" />
            <g stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
              <path d="M12 2.5v2.4M12 19.1v2.4M2.5 12h2.4M19.1 12h2.4" />
              <path d="M5.3 5.3 7 7M17 17l1.7 1.7M18.7 5.3 17 7M7 17l-1.7 1.7" />
            </g>
          </svg>
          <svg v-else viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
            <path
              d="M20.5 14.2A8.6 8.6 0 0 1 9.8 3.5a8.6 8.6 0 1 0 10.7 10.7Z"
              fill="currentColor"
            />
          </svg>
        </button>

        <a class="button button--ghost header__github" :href="links.repo" target="_blank" rel="noreferrer">
          {{ t('nav.github') }}
        </a>
      </div>
    </div>
  </header>
</template>

<style scoped>
.header {
  position: sticky;
  top: 0;
  z-index: 20;
  height: var(--header-height);
  background: color-mix(in srgb, var(--bg) 88%, transparent);
  backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--border);
}

.header__inner {
  display: flex;
  align-items: center;
  gap: 24px;
  height: 100%;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-weight: 700;
  font-size: 17px;
}

.brand__icon {
  border-radius: 8px;
}

.nav {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-inline-start: auto;
}

.nav__link {
  padding: 6px 12px;
  border-radius: var(--radius-sm);
  color: var(--text-muted);
  font-size: 14.5px;
  font-weight: 500;
  transition: color 0.16s ease, background-color 0.16s ease;
}

.nav__link:hover {
  color: var(--text);
  background: var(--bg-sunken);
}

.header__actions {
  display: flex;
  align-items: center;
  gap: 10px;
}

.select {
  height: 36px;
  padding: 0 10px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-raised);
  color: var(--text);
  font: inherit;
  font-size: 14px;
  cursor: pointer;
}

.icon-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-raised);
  color: var(--text);
  cursor: pointer;
  transition: border-color 0.16s ease, color 0.16s ease;
}

.icon-button:hover {
  border-color: var(--brand);
  color: var(--brand);
}

.header__github {
  min-height: 36px;
  padding: 0 14px;
  font-size: 14px;
}

@media (max-width: 960px) {
  .nav {
    display: none;
  }

  .header__actions {
    margin-inline-start: auto;
  }
}

@media (max-width: 520px) {
  .header__github {
    display: none;
  }
}
</style>
