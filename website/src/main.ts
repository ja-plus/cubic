import { createApp } from 'vue'

import App from './App.vue'
import { detectLocale, i18n, loadLocale } from './i18n'
import './styles/main.css'

// The first paint waits for one language chunk, so the visitor never sees another
// language's text flash by.
loadLocale(detectLocale()).then(() => {
  createApp(App).use(i18n).mount('#app')
})
