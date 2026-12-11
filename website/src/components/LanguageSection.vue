<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { LOCALES } from '@/i18n'

const { t } = useI18n()
</script>

<template>
  <section id="languages" class="section section--sunken">
    <div class="container">
      <div class="section__head">
        <h2 class="section__title">{{ t('languages.title') }}</h2>
        <p class="section__subtitle">{{ t('languages.body') }}</p>
      </div>

      <ul class="tags">
        <li v-for="item in LOCALES" :key="item.code" class="tag">
          {{ item.label }}
        </li>
      </ul>

      <div class="limits">
        <h3 class="limits__title">{{ t('limits.title') }}</h3>
        <ul class="limits__list">
          <li>{{ t('limits.swarm') }}</li>
          <li>{{ t('limits.compose') }}</li>
          <li>{{ t('limits.cpui') }}</li>
        </ul>
        <p class="section__note">{{ t('languages.note') }}</p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.tag {
  padding: 8px 16px;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  background: var(--bg-raised);
  font-size: 15px;
  font-weight: 500;
}

.limits {
  margin-top: 48px;
  padding-top: 32px;
  border-top: 1px solid var(--border);
}

.limits__title {
  font-size: 18px;
}

.limits__list {
  margin: 12px 0 0;
  padding-inline-start: 20px;
  color: var(--text-muted);
  font-size: 15px;
}

.limits__list li + li {
  margin-top: 6px;
}
</style>
