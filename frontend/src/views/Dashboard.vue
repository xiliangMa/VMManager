<template>
  <div class="dashboard">
    <el-row :gutter="20">
      <el-col :span="8">
        <el-card shadow="hover">
          <template #header>虚拟机总数</template>
          <div class="stat-value">{{ stats.vmCount }}</div>
        </el-card>
      </el-col>
      <el-col :span="8">
        <el-card shadow="hover">
          <template #header>运行中</template>
          <div class="stat-value running">{{ stats.runningCount }}</div>
        </el-card>
      </el-col>
      <el-col :span="8">
        <el-card shadow="hover">
          <template #header>已停止</template>
          <div class="stat-value stopped">{{ stats.stoppedCount }}</div>
        </el-card>
      </el-col>
    </el-row>
    
    <el-card style="margin-top: 20px">
      <template #header>
        <span>快速操作</span>
      </template>
      <el-button type="primary" @click="$router.push('/vms')">管理虚拟机</el-button>
      <el-button v-if="authStore.isAdmin" type="success" @click="$router.push('/templates')">管理模板</el-button>
      <el-button v-if="authStore.isAdmin" type="warning" @click="$router.push('/users')">用户管理</el-button>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, reactive } from 'vue';
import { vmApi, type VM } from '../api/vm';
import { useAuthStore } from '../stores/auth';

const authStore = useAuthStore();
const stats = reactive({
  vmCount: 0,
  runningCount: 0,
  stoppedCount: 0,
});

async function loadStats() {
  try {
    const response = await vmApi.list(1, 100);
    const vms: VM[] = response.data;
    stats.vmCount = vms.length;
    stats.runningCount = vms.filter(v => v.status === 'running').length;
    stats.stoppedCount = vms.filter(v => v.status === 'stopped').length;
  } catch (error) {
    console.error('Failed to load stats:', error);
  }
}

onMounted(loadStats);
</script>

<style scoped>
.stat-value {
  font-size: 36px;
  font-weight: bold;
  text-align: center;
}

.stat-value.running {
  color: #67c23a;
}

.stat-value.stopped {
  color: #909399;
}
</style>
