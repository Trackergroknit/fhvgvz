// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
import { createApp } from 'vue'
import { createPinia } from 'pinia'

import App from '@/App.vue'
import router from '@/router'
import { useThemeStore } from '@/stores/theme'

import '@/assets/styles/main.css'

const app = createApp(App)
const pinia = createPinia()

app.use(pinia)
app.use(router)

useThemeStore(pinia).init()

app.mount('#app')
