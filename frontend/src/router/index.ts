import { createRouter, createWebHistory } from 'vue-router';
import { useAuthStore } from '../stores/auth';

const routes = [
  {
    path: '/login',
    name: 'Login',
    component: () => import('../views/Login.vue'),
    meta: { public: true },
  },
  {
    path: '/',
    name: 'Dashboard',
    component: () => import('../views/Dashboard.vue'),
  },
  {
    path: '/vms',
    name: 'VMList',
    component: () => import('../views/VMList.vue'),
  },
  {
    path: '/templates',
    name: 'TemplateList',
    component: () => import('../views/TemplateList.vue'),
    meta: { admin: true },
  },
  {
    path: '/users',
    name: 'UserList',
    component: () => import('../views/UserList.vue'),
    meta: { admin: true },
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

router.beforeEach((to, _from, next) => {
  const authStore = useAuthStore();
  
  if (to.meta.public) {
    next();
  } else if (!authStore.isLoggedIn) {
    next('/login');
  } else if (to.meta.admin && !authStore.isAdmin) {
    next('/');
  } else {
    next();
  }
});

export default router;
