<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { pages } from '@/site'

const { t } = useI18n()
</script>

<template>
  <section id="features" class="section">
    <div class="container">
      <div class="section__head">
        <h2 class="section__title">{{ t('nav.features') }}</h2>
      </div>

      <ul class="grid">
        <li v-for="page in pages" :key="page.id" class="card item">
          <h3 class="item__name">{{ t(page.name) }}</h3>
          <p class="item__body">{{ t(page.body) }}</p>
        </li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
.grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 20px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.item {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.item__name {
  font-size: 17px;
}

.item__body {
  color: var(--text-muted);
  font-size: 14.5px;
}

/* Nine pages in three even columns; nothing spans, so the grid stays rectangular. */
@media (max-width: 960px) {
  .grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 600px) {
  .grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
