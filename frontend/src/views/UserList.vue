<template>
  <div class="user-list">
    <el-card>
      <template #header>
        <span>用户管理</span>
      </template>
      
      <el-table :data="users" style="width: 100%">
        <el-table-column prop="id" label="ID" width="80" />
        <el-table-column prop="username" label="用户名" />
        <el-table-column prop="role" label="角色">
          <template #default="{ row }">
            <el-tag :type="row.role === 'admin' ? 'warning' : 'primary'">{{ row.role }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" />
        <el-table-column label="操作">
          <template #default="{ row }">
            <el-button type="warning" size="small" @click="editUser(row)">编辑</el-button>
            <el-button type="danger" size="small" @click="deleteUser(row.id)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
    
    <el-dialog v-model="showEditDialog" title="编辑用户">
      <el-form :model="editForm" label-width="100px">
        <el-form-item label="用户名">
          <el-input v-model="editForm.username" />
        </el-form-item>
        <el-form-item label="角色">
          <el-select v-model="editForm.role">
            <el-option label="用户" value="user" />
            <el-option label="管理员" value="admin" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showEditDialog = false">取消</el-button>
        <el-button type="primary" @click="updateUser">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue';
import { ElMessage } from 'element-plus';
import { userApi, type User } from '../api';

const users = ref<User[]>([]);
const showEditDialog = ref(false);
const editForm = reactive({ id: 0, username: '', role: '' });

async function loadUsers() {
  try {
    const response = await userApi.list(1, 100);
    users.value = response.data;
  } catch (error) {
    ElMessage.error('加载用户列表失败');
  }
}

function editUser(user: User) {
  editForm.id = user.id;
  editForm.username = user.username;
  editForm.role = user.role;
  showEditDialog.value = true;
}

async function updateUser() {
  try {
    await userApi.update(editForm.id, { username: editForm.username, role: editForm.role });
    ElMessage.success('更新成功');
    showEditDialog.value = false;
    loadUsers();
  } catch (error) {
    ElMessage.error('更新失败');
  }
}

async function deleteUser(id: number) {
  try {
    await userApi.delete(id);
    ElMessage.success('删除成功');
    loadUsers();
  } catch (error) {
    ElMessage.error('删除失败');
  }
}

onMounted(loadUsers);
</script>
