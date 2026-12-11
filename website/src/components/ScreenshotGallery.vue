<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { pages, shotUrl } from '@/site'
import { useTheme } from '@/composables/useTheme'

const { locale, t } = useI18n()
const { theme } = useTheme()

const activeId = ref('containers')
const active = computed(() => pages.find((page) => page.id === activeId.value) ?? pages[0])

// The gallery follows the site theme, which is also what the app's own switch does.
const dark = computed(() => theme.value === 'dark')

// Only two pages have a dark screenshot; the rest fall back to the light one.
const currentShot = computed(() => shotUrl(locale.value, active.value.id, dark.value && active.value.dark))

// Preload the other screenshots so switching pages or language does not flash.
watch(
  [locale, dark],
  ([code, isDark]) => {
    for (const page of pages) {
      const image = new Image()
      image.src = shotUrl(code, page.id, isDark && page.dark)
    }
  },
  { immediate: true },
)
</script>

<template>
  <section id="screenshots" class="section section--sunken">
    <div class="container">
      <div class="section__head">
        <h2 class="section__title">{{ t('screenshots.title') }}</h2>
        <p class="section__subtitle">{{ t('screenshots.subtitle') }}</p>
      </div>

      <div class="gallery">
        <div class="gallery__tabs" role="tablist" :aria-label="t('screenshots.title')">
          <button
            v-for="page in pages"
            :key="page.id"
            class="tab"
            type="button"
            role="tab"
            :aria-selected="page.id === activeId"
            :class="{ 'tab--active': page.id === activeId }"
            @click="activeId = page.id"
          >
            {{ t(page.name) }}
          </button>
        </div>

        <div class="gallery__stage card">
          <img
            class="gallery__shot"
            :src="currentShot"
            :alt="t(active.name)"
            width="1280"
            height="800"
          />
        </div>

        <div class="gallery__caption">
          <h3 class="gallery__name">{{ t(active.name) }}</h3>
          <p class="gallery__body">{{ t(active.body) }}</p>
        </div>
      </div>

      <p class="section__note">{{ t('screenshots.note') }}</p>
    </div>
  </section>
</template>

<style scoped>
.gallery {
  display: grid;
  gap: 20px;
}

.gallery__tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.tab {
  padding: 7px 14px;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  background: var(--bg-raised);
  color: var(--text-muted);
  font: inherit;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition:
    border-color 0.16s ease,
    color 0.16s ease,
    background-color 0.16s ease;
}

.tab:hover {
  border-color: var(--brand);
  color: var(--text);
}

.tab--active {
  background: var(--brand);
  border-color: var(--brand);
  color: var(--text-on-brand);
}

.gallery__stage {
  padding: 0;
  overflow: hidden;
}

.gallery__shot {
  width: 100%;
  height: auto;
}

.gallery__caption {
  max-width: 780px;
}

.gallery__name {
  font-size: 20px;
}

.gallery__body {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 15px;
}
</style>
