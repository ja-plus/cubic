import { fileURLToPath, URL } from 'node:url'

import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

// The site is published to https://ja-plus.github.io/cubic/, so every asset URL has to
// carry that prefix. Override it with SITE_BASE when serving from a different path
// (a custom domain, or `vite preview` at the root).
const base = process.env.SITE_BASE ?? '/cubic/'

export default defineConfig({
  base,
  plugins: [vue()],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  build: {
    target: 'es2020',
    // Screenshots live in public/ and are already compressed; the JS is small enough
    // that a single chunk is easier to cache than several.
    assetsInlineLimit: 0,
    cssCodeSplit: false,
  },
})
