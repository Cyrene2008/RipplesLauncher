import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { addCollection } from '@iconify/vue'
import fluentIcons from '@/assets/fluent-icons.json'
import App from './App.vue'
import router from './router'
import 'vue-fluent-widgets/style.css'
import './styles/main.css'

// Bundle the Fluent icon set so the shell stays usable offline.
addCollection(fluentIcons as Parameters<typeof addCollection>[0])

createApp(App).use(createPinia()).use(router).mount('#app')
