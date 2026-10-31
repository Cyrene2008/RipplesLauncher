import { createRouter, createWebHashHistory } from 'vue-router'
import MainLayout from '@/layouts/MainLayout.vue'
import SettingsLayout from '@/layouts/SettingsLayout.vue'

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
          meta: { title: '启动', icon: 'play-20-regular', top: 'launch' },
        },
        {
          path: 'download',
          name: 'download',
          component: () => import('@/views/DownloadView.vue'),
          meta: { title: '下载', icon: 'arrow-download-20-regular', top: 'download' },
        },
        {
          path: 'downloads',
          name: 'downloads',
          component: () => import('@/views/DownloadsView.vue'),
          meta: { title: '下载列表', icon: 'arrow-download-20-regular', top: 'download' },
        },
        {
          path: 'instances',
          name: 'instances',
          component: () => import('@/views/InstancesView.vue'),
          meta: { title: '世界', icon: 'apps-list-20-regular', top: 'world' },
        },
        {
          path: 'instances/:id',
          name: 'instance-detail',
          component: () => import('@/views/InstanceDetailView.vue'),
          props: true,
          meta: { title: '世界的一页', icon: 'apps-list-20-regular', top: 'world' },
        },
        {
          path: 'account',
          name: 'account',
          component: () => import('@/views/AccountView.vue'),
          meta: { title: '账号', icon: 'person-20-regular', top: 'account' },
        },
        {
          path: 'tasks',
          name: 'tasks',
          component: () => import('@/views/TasksView.vue'),
          meta: { title: '任务', icon: 'task-list-20-regular', top: 'tasks' },
        },
        {
          path: 'logs',
          name: 'logs',
          component: () => import('@/views/LogsView.vue'),
          meta: { title: '心跳', icon: 'document-text-20-regular', top: 'logs' },
        },
        {
          path: 'settings',
          component: SettingsLayout,
          redirect: '/settings/launch',
          children: [
            {
              path: 'launch',
              name: 'settings-launch',
              component: () => import('@/views/SettingsView.vue'),
              props: { section: 'launch' },
              meta: { title: '设置', icon: 'settings-20-regular', top: 'settings' },
            },
            {
              path: 'personalize',
              name: 'settings-personalize',
              component: () => import('@/views/SettingsView.vue'),
              props: { section: 'personalize' },
              meta: { title: '设置', icon: 'settings-20-regular', top: 'settings' },
            },
            {
              path: 'others',
              name: 'settings-others',
              component: () => import('@/views/SettingsView.vue'),
              props: { section: 'others' },
              meta: { title: '设置', icon: 'settings-20-regular', top: 'settings' },
            },
          ],
        },
        {
          path: 'more',
          name: 'more',
          component: () => import('@/views/MoreView.vue'),
          meta: { title: '更多', icon: 'apps-20-regular', top: 'more' },
        },
        {
          path: 'about',
          name: 'about',
          component: () => import('@/views/AboutView.vue'),
          meta: { title: '关于人家', icon: 'info-20-regular', top: 'more' },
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
