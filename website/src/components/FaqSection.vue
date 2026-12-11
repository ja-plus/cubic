<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const entries = [
  { q: 'faq.q1', a: 'faq.a1' },
  { q: 'faq.q2', a: 'faq.a2' },
  { q: 'faq.q3', a: 'faq.a3' },
] as const

const answers = computed(() => entries.map((entry) => ({ q: t(entry.q), a: t(entry.a) })))
</script>

<template>
  <section id="faq" class="section">
    <div class="container">
      <div class="section__head">
        <h2 class="section__title">{{ t('faq.title') }}</h2>
      </div>

      <div class="list">
        <details v-for="item in answers" :key="item.q" class="card item" open>
          <summary class="item__question">{{ item.q }}</summary>
          <p class="item__answer">{{ item.a }}</p>
        </details>
      </div>
    </div>
  </section>
</template>

<style scoped>
.list {
  display: grid;
  gap: 14px;
  max-width: 860px;
}

.item {
  padding: 0;
}

.item__question {
  padding: 20px 24px;
  font-size: 16.5px;
  font-weight: 600;
  cursor: pointer;
  list-style: none;
}

.item__question::-webkit-details-marker {
  display: none;
}

.item__question::after {
  content: '+';
  float: right;
  color: var(--text-muted);
  font-weight: 400;
}

.item[open] .item__question::after {
  content: '−';
}

.item__answer {
  padding: 0 24px 22px;
  color: var(--text-muted);
  font-size: 15px;
}
</style>
