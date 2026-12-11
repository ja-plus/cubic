<script setup lang="ts">
import { watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'

import FaqSection from '@/components/FaqSection.vue'
import FeatureGrid from '@/components/FeatureGrid.vue'
import HeroSection from '@/components/HeroSection.vue'
import InstallSection from '@/components/InstallSection.vue'
import LanguageSection from '@/components/LanguageSection.vue'
import ScreenshotGallery from '@/components/ScreenshotGallery.vue'
import SiteFooter from '@/components/SiteFooter.vue'
import SiteHeader from '@/components/SiteHeader.vue'

const { t, locale } = useI18n()

// Keep the tab title and the language attribute in step with the chosen language.
watchEffect(() => {
  document.title = t('meta.title')
  document.documentElement.lang = locale.value

  const description = document.querySelector('meta[name="description"]')
  if (description) description.setAttribute('content', t('meta.description'))
})
</script>

<template>
  <SiteHeader />
  <main>
    <HeroSection />
    <ScreenshotGallery />
    <FeatureGrid />
    <InstallSection />
    <LanguageSection />
    <FaqSection />
  </main>
  <SiteFooter />
</template>
