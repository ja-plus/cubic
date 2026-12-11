<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { links, shotUrl } from '@/site'
import { useTheme } from '@/composables/useTheme'

const { locale, t } = useI18n()
const { theme } = useTheme()

const highlights = [
  { icon: 'cpu', title: 'highlight.native.title', body: 'highlight.native.body' },
  { icon: 'box', title: 'highlight.control.title', body: 'highlight.control.body' },
  { icon: 'layers', title: 'highlight.storage.title', body: 'highlight.storage.body' },
] as const

const heroShot = computed(() =>
  shotUrl(locale.value, 'containers', theme.value === 'dark'),
)
</script>

<template>
  <section id="top" class="hero">
    <div class="container hero__inner">
      <div class="hero__copy">
        <a class="badge" :href="links.release" target="_blank" rel="noreferrer">
          <span class="badge__dot" aria-hidden="true"></span>
          {{ t('hero.badge') }}
        </a>

        <h1 class="hero__title">{{ t('hero.tagline') }}</h1>
        <p class="hero__description">{{ t('hero.description') }}</p>

        <div class="hero__actions">
          <a class="button button--primary" :href="links.release" target="_blank" rel="noreferrer">
            <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
              <path
                d="M12 3.5v11m0 0 4.2-4.2M12 14.5 7.8 10.3M4.5 19.5h15"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
            {{ t('hero.download') }}
          </a>
          <a class="button button--ghost" :href="links.repo" target="_blank" rel="noreferrer">
            {{ t('hero.github') }}
          </a>
        </div>

        <p class="hero__meta">
          {{ t('hero.downloadMeta') }} ·
          <a class="link" :href="links.release" target="_blank" rel="noreferrer">
            {{ t('hero.release') }}
          </a>
        </p>

        <p class="hero__pages">{{ t('hero.pages') }}</p>
      </div>

      <div class="hero__media">
        <div class="window">
          <div class="window__bar" aria-hidden="true">
            <span></span><span></span><span></span>
          </div>
          <img
            class="window__shot"
            :src="heroShot"
            :alt="t('screenshots.title')"
            width="1280"
            height="800"
            fetchpriority="high"
          />
        </div>
      </div>
    </div>

    <div class="container">
      <ul class="highlights">
        <li v-for="item in highlights" :key="item.title" class="card highlight">
          <span class="highlight__icon" aria-hidden="true">
            <svg v-if="item.icon === 'cpu'" viewBox="0 0 24 24" width="20" height="20">
              <rect x="7" y="7" width="10" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.8" />
              <g stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
                <path d="M10 3.5v3M14 3.5v3M10 17.5v3M14 17.5v3M3.5 10h3M3.5 14h3M17.5 10h3M17.5 14h3" />
              </g>
            </svg>
            <svg v-else-if="item.icon === 'box'" viewBox="0 0 24 24" width="20" height="20">
              <path
                d="M12 3 20 7.5v9L12 21l-8-4.5v-9L12 3Zm0 0v18M20 7.5 12 12 4 7.5"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
              />
            </svg>
            <svg v-else viewBox="0 0 24 24" width="20" height="20">
              <path
                d="m12 3 8.5 4.5L12 12 3.5 7.5 12 3Zm8.5 9L12 16.5 3.5 12m17 4.5L12 21l-8.5-4.5"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
              />
            </svg>
          </span>
          <h2 class="highlight__title">{{ t(item.title) }}</h2>
          <p class="highlight__body">{{ t(item.body) }}</p>
        </li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
.hero {
  padding: 72px 0 88px;
  background:
    radial-gradient(1200px 520px at 50% -120px, color-mix(in srgb, var(--brand) 12%, transparent), transparent),
    var(--bg);
}

.hero__inner {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.08fr);
  gap: 56px;
  align-items: center;
}

.badge {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 5px 12px;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  background: var(--bg-raised);
  color: var(--text-muted);
  font-size: 13px;
  font-weight: 600;
}

.badge:hover {
  border-color: var(--brand);
  color: var(--brand);
}

.badge__dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--brand);
}

.hero__title {
  margin-top: 20px;
  font-size: clamp(34px, 4.6vw, 54px);
  letter-spacing: -0.028em;
}

.hero__description {
  margin-top: 18px;
  color: var(--text-muted);
  font-size: 17px;
  max-width: 54ch;
}

.hero__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 28px;
}

.hero__meta {
  margin-top: 14px;
  color: var(--text-muted);
  font-size: 13.5px;
}

.link {
  color: var(--brand);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.hero__pages {
  margin-top: 28px;
  padding-top: 20px;
  border-top: 1px solid var(--border);
  color: var(--text-muted);
  font-size: 13.5px;
}

.window {
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  background: var(--bg-raised);
  box-shadow: var(--shadow-lg);
  overflow: hidden;
}

.window__bar {
  display: flex;
  gap: 7px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-sunken);
}

.window__bar span {
  width: 11px;
  height: 11px;
  border-radius: 50%;
  background: var(--border-strong);
}

.window__shot {
  width: 100%;
  height: auto;
}

.highlights {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 20px;
  margin: 64px 0 0;
  padding: 0;
  list-style: none;
}

.highlight__icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  background: color-mix(in srgb, var(--brand) 12%, transparent);
  color: var(--brand);
}

.highlight__title {
  margin-top: 16px;
  font-size: 17px;
}

.highlight__body {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 14.5px;
}

@media (max-width: 960px) {
  .hero__inner {
    grid-template-columns: minmax(0, 1fr);
    gap: 40px;
  }

  .highlights {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
