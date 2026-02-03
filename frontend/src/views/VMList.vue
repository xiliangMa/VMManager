<template>
  <div class="vm-list">
    <el-card>
      <template #header>
        <div class="card-header">
          <span>虚拟机管理</span>
          <el-button type="primary" @click="showCreateDialog = true">创建虚拟机</el-button>
        </div>
      </template>
      
      <el-table :data="vms" style="width: 100%">
        <el-table-column prop="name" label="名称" />
        <el-table-column prop="status" label="状态">
          <template #default="{ row }">
            <el-tag :type="getStatusType(row.status)">{{ row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="vnc_port" label="VNC端口">
          <template #default="{ row }">
            {{ row.vnc_port || '-' }}
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" />
        <el-table-column label="操作">
          <template #default="{ row }">
            <el-button-group>
              <el-button v-if="row.status === 'stopped'" type="success" size="small" @click="startVM(row.id)">启动</el-button>
              <el-button v-if="row.status === 'running'" type="warning" size="small" @click="stopVM(row.id)">停止</el-button>
              <el-button v-if="row.status === 'running'" type="info" size="small" @click="restartVM(row.id)">重启</el-button>
              <el-button type="danger" size="small" @click="deleteVM(row.id)">删除</el-button>
            </el-button-group>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
    
    <el-dialog v-model="showCreateDialog" title="创建虚拟机">
      <el-form :model="createForm" label-width="100px">
        <el-form-item label="名称">
          <el-input v-model="createForm.name" />
        </el-form-item>
        <el-form-item label="模板">
          <el-select v-model="createForm.template_id" placeholder="选择模板">
            <el-option v-for="t in templates" :key="t.id" :label="t.name" :value="t.id" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCreateDialog = false">取消</el-button>
        <el-button type="primary" @click="createVM">创建</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { vmApi, templateApi, type VM, type Template } from '../api';

const vms = ref<VM[]>([]);
const templates = ref<Template[]>([]);
const showCreateDialog = ref(false);
const createForm = reactive({ name: '', template_id: 0 });

async function loadVMs() {
  try {
    const response = await vmApi.list(1, 100);
    vms.value = response.data;
  } catch (error) {
    ElMessage.error('加载虚拟机列表失败');
  }
}

async function loadTemplates() {
  try {
    const response = await templateApi.list(1, 100);
    templates.value = response.data;
  } catch (error) {
    console.error('加载模板列表失败');
  }
}

async function createVM() {
  try {
    await vmApi.create(createForm);
    ElMessage.success('创建成功');
    showCreateDialog.value = false;
    loadVMs();
  } catch (error) {
    ElMessage.error('创建失败');
  }
}

async function startVM(id: number) {
  try {
    await vmApi.start(id);
    ElMessage.success('启动成功');
    loadVMs();
  } catch (error) {
    ElMessage.error('启动失败');
  }
}

async function stopVM(id: number) {
  try {
    await vmApi.stop(id);
    ElMessage.success('停止成功');
    loadVMs();
  } catch (error) {
    ElMessage.error('停止失败');
  }
}

async function restartVM(id: number) {
  try {
    await vmApi.restart(id);
    ElMessage.success('重启成功');
    loadVMs();
  } catch (error) {
    ElMessage.error('重启失败');
  }
}

async function deleteVM(id: number) {
  try {
    await ElMessageBox.confirm('确定要删除此虚拟机吗?', '确认');
    await vmApi.delete(id);
    ElMessage.success('删除成功');
    loadVMs();
  } catch (error) {
    if (error !== 'cancel') {
      ElMessage.error('删除失败');
    }
  }
}

function getStatusType(status: string): string {
  const map: Record<string, string> = {
    running: 'success',
    stopped: 'info',
    paused: 'warning',
  };
  return map[status] || 'info';
}

onMounted(() => {
  loadVMs();
  loadTemplates();
});
</script>

<style scoped>
.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
</style>
