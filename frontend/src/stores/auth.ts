import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { authApi, type User } from '../api/auth';

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem('token'));
  const user = ref<User | null>(null);
  const loading = ref(false);

  const isLoggedIn = computed(() => !!token.value);
  const isAdmin = computed(() => user.value?.role === 'admin');

  async function login(username: string, password: string) {
    loading.value = true;
    try {
      const response = await authApi.login({ username, password });
      token.value = response.data.token;
      user.value = response.data.user;
      localStorage.setItem('token', response.data.token);
      return true;
    } catch {
      return false;
    } finally {
      loading.value = false;
    }
  }

  async function register(username: string, password: string) {
    loading.value = true;
    try {
      const response = await authApi.register({ username, password });
      token.value = response.data.token;
      user.value = response.data.user;
      localStorage.setItem('token', response.data.token);
      return true;
    } catch {
      return false;
    } finally {
      loading.value = false;
    }
  }

  async function fetchUser() {
    if (!token.value) return;
    try {
      const response = await authApi.me();
      user.value = response.data;
    } catch {
      logout();
    }
  }

  function logout() {
    token.value = null;
    user.value = null;
    localStorage.removeItem('token');
  }

  if (token.value) {
    fetchUser();
  }

  return {
    token,
    user,
    loading,
    isLoggedIn,
    isAdmin,
    login,
    register,
    fetchUser,
    logout,
  };
});
