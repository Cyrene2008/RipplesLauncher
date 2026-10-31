import { createRouter, createWebHashHistory } from 'vue-router'
import MainLayout from '@/layouts/MainLayout.vue'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      component: MainLayout,
      children: [
        {
          path: '',
          name: 'home',
          component: () => import('@/views/HomeView.vue'),
          meta: { title: '首页', icon: 'home-20-regular' },
        },
        {
          path: 'instances',
          name: 'instances',
          component: () => import('@/views/InstancesView.vue'),
          meta: { title: '世界', icon: 'apps-list-20-regular' },
        },
        {
          path: 'instances/:id',
          name: 'instance-detail',
          component: () => import('@/views/InstanceDetailView.vue'),
          props: true,
          meta: { title: '世界的一页', icon: 'apps-list-20-regular' },
        },
        {
          path: 'account',
          name: 'account',
          component: () => import('@/views/AccountView.vue'),
          meta: { title: '账号', icon: 'person-20-regular' },
        },
        {
          path: 'tasks',
          name: 'tasks',
          component: () => import('@/views/TasksView.vue'),
          meta: { title: '任务', icon: 'task-list-20-regular' },
        },
        {
          path: 'logs',
          name: 'logs',
          component: () => import('@/views/LogsView.vue'),
          meta: { title: '心跳', icon: 'document-text-20-regular' },
        },
        {
          path: 'settings',
          name: 'settings',
          component: () => import('@/views/SettingsView.vue'),
          meta: { title: '习惯', icon: 'settings-20-regular' },
        },
        {
          path: 'about',
          name: 'about',
          component: () => import('@/views/AboutView.vue'),
          meta: { title: '关于人家', icon: 'info-20-regular' },
        },
      ],
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/',
    },
  ],
})

export default router
