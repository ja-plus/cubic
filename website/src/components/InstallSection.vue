<script setup lang="ts">
import { useI18n } from 'vue-i18n'

import { links } from '@/site'

const { t } = useI18n()
</script>

<template>
  <section id="install" class="section">
    <div class="container">
      <div class="section__head">
        <h2 class="section__title">{{ t('install.title') }}</h2>
        <p class="section__subtitle">{{ t('install.subtitle') }}</p>
      </div>

      <div class="stack">
        <article class="card block">
          <h3 class="block__title">{{ t('install.deb.title') }}</h3>
          <p class="block__body">{{ t('install.deb.body') }}</p>
          <pre class="code"><code>curl -LO {{ links.download }}
sudo dpkg -i cubic_0.1.1_amd64.deb</code></pre>
        </article>

        <article class="card block">
          <h3 class="block__title">{{ t('install.source.title') }}</h3>
          <p class="block__body">{{ t('install.source.body') }}</p>
          <pre class="code"><code>git clone https://github.com/ja-plus/cubic.git
cd cubic
cargo run --release</code></pre>
        </article>

        <div class="pair">
          <article class="card block">
            <h3 class="block__title">{{ t('install.other.title') }}</h3>
            <p class="block__body">{{ t('install.other.body') }}</p>
          </article>

          <article class="card block">
            <h3 class="block__title">{{ t('install.config.title') }}</h3>
            <p class="block__body">{{ t('install.config.body') }}</p>
          </article>
        </div>
      </div>

      <div class="requirements">
        <h3 class="requirements__title">{{ t('requirements.title') }}</h3>
        <ul class="requirements__list">
          <li>{{ t('requirements.engine') }}</li>
          <li>{{ t('requirements.rust') }}</li>
          <li>{{ t('requirements.linux') }}</li>
        </ul>
      </div>
    </div>
  </section>
</template>

<style scoped>
.stack {
  display: grid;
  gap: 20px;
}

.pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 20px;
}

.block__title {
  font-size: 18px;
}

.block__body {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 15px;
}

.code {
  margin: 16px 0 0;
  padding: 16px 18px;
  border-radius: var(--radius-sm);
  background: var(--bg-code);
  color: #dbe7ff;
  font-size: 13.5px;
  line-height: 1.7;
  overflow-x: auto;
}

.requirements {
  margin-top: 40px;
  padding-top: 28px;
  border-top: 1px solid var(--border);
}

.requirements__title {
  font-size: 17px;
}

.requirements__list {
  margin: 12px 0 0;
  padding-inline-start: 20px;
  color: var(--text-muted);
  font-size: 15px;
}

.requirements__list li + li {
  margin-top: 6px;
}

@media (max-width: 860px) {
  .pair {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
