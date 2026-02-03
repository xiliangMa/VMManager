<template>
  <div class="template-list">
    <el-card>
      <template #header>
        <div class="card-header">
          <span>模板管理</span>
          <el-button type="primary" @click="showCreateDialog = true">上传模板</el-button>
        </div>
      </template>
      
      <el-table :data="templates" style="width: 100%">
        <el-table-column prop="name" label="名称" />
        <el-table-column prop="description" label="描述">
          <template #default="{ row }">
            {{ row.description || '-' }}
          </template>
        </el-table-column>
        <el-table-column prop="memory" label="内存(MB)" />
        <el-table-column prop="vcpu" label="CPU" />
        <el-table-column prop="is_public" label="公开">
          <template #default="{ row }">
            <el-tag :type="row.is_public ? 'success' : 'info'">{{ row.is_public ? '是' : '否' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" />
        <el-table-column label="操作">
          <template #default="{ row }">
            <el-button type="danger" size="small" @click="deleteTemplate(row.id)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
    
    <el-dialog v-model="showCreateDialog" title="上传模板">
      <el-form :model="createForm" label-width="100px">
        <el-form-item label="名称">
          <el-input v-model="createForm.name" />
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="createForm.description" type="textarea" />
        </el-form-item>
        <el-form-item label="文件路径">
          <el-input v-model="createForm.file_path" placeholder="/path/to/vm.qcow2" />
        </el-form-item>
        <el-form-item label="内存(MB)">
          <el-input-number v-model="createForm.memory" :min="512" />
        </el-form-item>
        <el-form-item label="CPU">
          <el-input-number v-model="createForm.vcpu" :min="1" :max="16" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCreateDialog = false">取消</el-button>
        <el-button type="primary" @click="createTemplate">创建</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue';
import { ElMessage } from 'element-plus';
import { templateApi, type Template } from '../api';

const templates = ref<Template[]>([]);
const showCreateDialog = ref(false);
const createForm = reactive({
  name: '',
  description: '',
  file_path: '',
  memory: 2048,
  vcpu: 2,
});

async function loadTemplates() {
  try {
    const response = await templateApi.list(1, 100);
    templates.value = response.data;
  } catch (error) {
    ElMessage.error('加载模板列表失败');
  }
}

async function createTemplate() {
  try {
    await templateApi.create(createForm);
    ElMessage.success('创建成功');
    showCreateDialog.value = false;
    loadTemplates();
  } catch (error) {
    ElMessage.error('创建失败');
  }
}

async function deleteTemplate(id: number) {
  try {
    await templateApi.delete(id);
    ElMessage.success('删除成功');
    loadTemplates();
  } catch (error) {
    ElMessage.error('删除失败');
  }
}

onMounted(loadTemplates);
</script>

<style scoped>
.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
</style>
