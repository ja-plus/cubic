<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { links } from '@/site'

const { t } = useI18n()

const year = new Date().getFullYear()
</script>

<template>
  <footer class="footer">
    <div class="container footer__inner">
      <div class="footer__brand">
        <span class="footer__name">Cubic</span>
        <span class="footer__meta">© {{ year }} · {{ t('footer.license') }}</span>
      </div>

      <nav class="footer__links">
        <a :href="links.repo" target="_blank" rel="noreferrer">{{ t('footer.source') }}</a>
        <a :href="links.readme" target="_blank" rel="noreferrer">{{ t('footer.readme') }}</a>
        <a :href="links.changelog" target="_blank" rel="noreferrer">{{ t('footer.changelog') }}</a>
        <a :href="links.issues" target="_blank" rel="noreferrer">{{ t('footer.issues') }}</a>
      </nav>

      <p class="footer__built">{{ t('footer.builtWith') }}</p>
    </div>
  </footer>
</template>

<style scoped>
.footer {
  padding: 36px 0;
  border-top: 1px solid var(--border);
  background: var(--bg-sunken);
}

.footer__inner {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 20px;
}

.footer__brand {
  display: flex;
  align-items: baseline;
  gap: 10px;
}

.footer__name {
  font-weight: 700;
}

.footer__meta,
.footer__built {
  color: var(--text-muted);
  font-size: 13.5px;
}

.footer__links {
  display: flex;
  flex-wrap: wrap;
  gap: 18px;
  margin-inline-start: auto;
  font-size: 14px;
  color: var(--text-muted);
}

.footer__links a:hover {
  color: var(--brand);
}

.footer__built {
  width: 100%;
}
</style>
