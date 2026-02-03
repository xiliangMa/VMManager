# x86平台ARM虚拟机管理系统

在x86平台上实现对ARM架构虚拟机的生命周期管理，提供后台服务和管理界面。

## 技术栈

- **后台服务**: Rust + Axum + Sea-ORM + SQLite
- **管理界面**: Vue 3 + TypeScript + Vite + Element Plus
- **虚拟化技术**: QEMU (支持ARM架构)
- **认证方式**: JWT Token

## 项目结构

```
VMManger/
├── backend/               # Rust 后端服务
│   ├── src/              # 源代码
│   ├── migrations/       # 数据库迁移
│   └── Cargo.toml
├── frontend/             # Vue 3 前端
│   ├── src/             # 源代码
│   └── package.json
└── docs/                 # 文档
```

## 快速开始

### 1. 启动后端服务

```bash
cd backend

# 复制环境变量文件
cp .env.example .env

# 运行数据库迁移
cargo run --release -- migrate

# 启动服务
cargo run --release -- serve
```

后端服务将在 `http://localhost:8080` 启动

### 2. 启动前端开发服务器

```bash
cd frontend

# 安装依赖
npm install

# 启动开发服务器
npm run dev
```

前端将在 `http://localhost:5173` 启动

### 3. 访问Swagger API文档

打开浏览器访问: `http://localhost:8080/swagger-ui`

## 环境变量

### 后端 (.env)

| 变量 | 说明 | 默认值 |
|------|------|--------|
| SERVER_PORT | 服务端口 | 8080 |
| JWT_SECRET | JWT密钥 | - |
| JWT_EXPIRATION | Token过期时间(秒) | 3600 |
| DATABASE_URL | 数据库URL | sqlite://vm_manager.db |
| UPLOAD_DIR | 上传目录 | ./uploads |
| QEMU_BINARY | QEMU可执行文件路径 | qemu-system-aarch64 |
| VNC_START_PORT | VNC起始端口 | 5900 |

## API接口

### 认证模块

- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录
- `GET /api/auth/me` - 获取当前用户

### 虚拟机管理

- `GET /api/vms` - 获取虚拟机列表
- `POST /api/vms` - 创建虚拟机
- `GET /api/vms/:id` - 获取虚拟机详情
- `POST /api/vms/:id/start` - 启动虚拟机
- `POST /api/vms/:id/stop` - 停止虚拟机
- `POST /api/vms/:id/restart` - 重启虚拟机
- `DELETE /api/vms/:id` - 删除虚拟机

### 模板管理

- `GET /api/templates` - 获取模板列表
- `POST /api/templates` - 上传模板(管理员)
- `DELETE /api/templates/:id` - 删除模板(管理员)

### 用户管理

- `GET /api/users` - 获取用户列表(管理员)
- `PUT /api/users/:id` - 更新用户(管理员)
- `DELETE /api/users/:id` - 删除用户(管理员)

## 权限说明

- **普通用户**: 可以管理自己的虚拟机，使用公开模板
- **管理员**: 可以管理所有虚拟机，管理模板，管理用户

## 技术特点

- 使用Sea-ORM进行数据库操作
- 使用Axum构建高性能REST API
- 使用JWT进行无状态认证
- 自动生成Swagger API文档
- 前后端分离架构

## 开发计划

1. 项目初始化 ✓
2. 后端核心功能
3. 虚拟机生命周期管理
4. 前端界面开发
5. 测试与优化
