# x86平台ARM虚拟机管理系统 - 设计文档

## 1. 项目概述

### 1.1 项目背景
在x86平台上实现对ARM架构虚拟机的生命周期管理，提供后台服务和管理界面，支持通过QEMU技术实现ARM虚拟化。

### 1.2 技术栈选型
- **后台服务**: Rust + Axum + Sea-ORM + SQLite
- **管理界面**: Vue 3 + TypeScript + Vite
- **虚拟化技术**: QEMU (支持ARM架构)
- **认证方式**: JWT Token
- **API文档**: Swagger (自动化生成)

---

## 2. 系统架构

### 2.1 整体架构图

```
┌─────────────────────────────────────────────────────────────────┐
│                        管理界面 (Vue 3 + TypeScript)              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐          │
│  │  虚拟机管理   │  │   模板管理   │  │   用户管理   │          │
│  └──────────────┘  └──────────────┘  └──────────────┘          │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼ HTTP API (Axum)
┌─────────────────────────────────────────────────────────────────┐
│                      后台服务 (Rust + axum)                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐          │
│  │  VM生命周期   │  │  模板管理    │  │   用户认证   │          │
│  └──────────────┘  └──────────────┘  └──────────────┘          │
│                              │                                   │
│              ┌───────────────┴───────────────┐                  │
│              ▼                               ▼                  │
│    ┌─────────────────┐              ┌─────────────────┐         │
│    │   Sea-ORM       │              │   QEMU CLI      │         │
│    │  (SQLite)       │              │   (arm虚拟化)   │         │
│    └─────────────────┘              └─────────────────┘         │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 组件职责

#### 2.2.1 后台服务 (Rust + Axum)
- 提供RESTful API接口
- 处理用户认证和授权
- 管理虚拟机生命周期
- 处理模板文件上传和存储
- 与QEMU进程交互

#### 2.2.2 管理界面 (Vue 3 + TypeScript)
- 用户友好的Web界面
- 虚拟机操作（创建、启动、停止、删除）
- 模板管理（上传、查看、使用）
- 用户管理（管理员功能）

#### 2.2.3 数据库 (SQLite)
- 存储用户信息
- 存储模板元数据
- 存储虚拟机实例信息

#### 2.2.4 QEMU集成层
- ARM虚拟机实例管理
- 进程启动和停止
- 状态监控
- VNC端口管理

---

## 3. 目录结构

```
VMManger/
├── backend/                          # Rust 后端
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs                   # 程序入口
│   │   ├── lib.rs                    # 模块导出
│   │   ├── config.rs                 # 配置加载
│   │   ├── entity/                   # 数据库实体
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   ├── template.rs
│   │   │   └── vm_instance.rs
│   │   ├── service/                  # 业务逻辑
│   │   │   ├── mod.rs
│   │   │   ├── user_service.rs
│   │   │   ├── vm_service.rs
│   │   │   └── template_service.rs
│   │   ├── handler/                  # HTTP处理器
│   │   │   ├── mod.rs
│   │   │   ├── auth_handler.rs
│   │   │   ├── vm_handler.rs
│   │   │   └── template_handler.rs
│   │   ├── middleware/               # 中间件
│   │   │   ├── mod.rs
│   │   │   └── auth.rs
│   │   ├── qemu/                     # QEMU交互层
│   │   │   ├── mod.rs
│   │   │   └── qemu_manager.rs
│   │   └── dto/                      # 数据传输对象
│   │       └── mod.rs
│   └── migrations/                   # 数据库迁移
├── frontend/                         # Vue 3 前端
│   ├── package.json
│   ├── vite.config.ts
│   ├── tsconfig.json
│   ├── src/
│   │   ├── main.ts
│   │   ├── App.vue
│   │   ├── api/                      # API调用层
│   │   │   ├── client.ts
│   │   │   ├── auth.ts
│   │   │   └── vm.ts
│   │   ├── views/                    # 页面组件
│   │   │   ├── Dashboard.vue
│   │   │   ├── VMList.vue
│   │   │   ├── TemplateList.vue
│   │   │   └── UserList.vue
│   │   ├── components/               # 通用组件
│   │   │   ├── Header.vue
│   │   │   ├── Sidebar.vue
│   │   │   ├── VMTable.vue
│   │   │   └── TemplateCard.vue
│   │   ├── stores/                   # Pinia状态管理
│   │   │   ├── auth.ts
│   │   │   └── vm.ts
│   │   ├── router/                   # Vue Router
│   │   │   └── index.ts
│   │   ├── types/                    # TypeScript类型定义
│   │   │   └── index.ts
│   │   └── styles/                   # 样式文件
│   │       └── main.css
│   └── public/
├── docs/                             # 文档
├── scripts/                          # 脚本
├── .env                              # 环境变量示例
├── .env.example
└── README.md
```

---

## 4. 数据库设计

### 4.1 用户表 (users)

| 字段名 | 类型 | 约束 | 说明 |
|--------|------|------|------|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT | 用户ID |
| username | VARCHAR(64) | UNIQUE NOT NULL | 用户名 |
| password | VARCHAR(255) | NOT NULL | 密码（哈希存储） |
| role | VARCHAR(20) | DEFAULT 'user' | 角色：'admin' 或 'user' |
| created_at | DATETIME | DEFAULT CURRENT_TIMESTAMP | 创建时间 |
| updated_at | DATETIME | DEFAULT CURRENT_TIMESTAMP | 更新时间 |

### 4.2 模板表 (templates)

| 字段名 | 类型 | 约束 | 说明 |
|--------|------|------|------|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT | 模板ID |
| name | VARCHAR(128) | NOT NULL | 模板名称 |
| description | TEXT | NULL | 模板描述 |
| file_path | VARCHAR(512) | NOT NULL | QCOW2镜像文件路径 |
| disk_size | INTEGER | NULL | 磁盘大小（GB） |
| memory | INTEGER | NULL | 内存大小（MB） |
| vcpu | INTEGER | DEFAULT 1 | 虚拟CPU数量 |
| is_public | BOOLEAN | DEFAULT FALSE | 是否公开 |
| created_by | INTEGER | REFERENCES users(id) | 创建者ID |
| created_at | DATETIME | DEFAULT CURRENT_TIMESTAMP | 创建时间 |

### 4.3 虚拟机实例表 (vm_instances)

| 字段名 | 类型 | 约束 | 说明 |
|--------|------|------|------|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT | 虚拟机ID |
| name | VARCHAR(128) | NOT NULL | 虚拟机名称 |
| template_id | INTEGER | REFERENCES templates(id) | 关联模板ID |
| owner_id | INTEGER | REFERENCES users(id) | 所有者ID |
| status | VARCHAR(20) | DEFAULT 'stopped' | 状态：'running'/'stopped'/'paused'/'suspended' |
| config | TEXT | NOT NULL | 额外配置（JSON格式） |
| qemu_pid | INTEGER | NULL | QEMU进程PID |
| vnc_port | INTEGER | NULL | VNC端口号 |
| created_at | DATETIME | DEFAULT CURRENT_TIMESTAMP | 创建时间 |
| updated_at | DATETIME | DEFAULT CURRENT_TIMESTAMP | 更新时间 |

### 4.4 ER图

```
┌─────────────┐       ┌─────────────────┐       ┌─────────────┐
│    users    │       │     templates   │       │ vm_instances│
├─────────────┤       ├─────────────────┤       ├─────────────┤
│ id (PK)     │       │ id (PK)         │       │ id (PK)     │
│ username    │       │ name            │       │ name        │
│ password    │       │ file_path       │◄──────┤ template_id │
│ role        │       │ disk_size       │       │ owner_id    │
│ created_at  │       │ memory          │       │ status      │
└─────────────┘       │ vcpu            │       │ config      │
       │              │ is_public       │       │ qemu_pid    │
       │              │ created_by (FK) │       │ vnc_port    │
       │              └─────────────────┘       └─────────────┘
       │                      ▲
       │                      │
       └──────────────────────┘
              (created_by)
```

---

## 5. API接口设计

### 5.1 认证模块 (Authentication)

| 方法 | 路径 | 说明 | 请求参数 | 响应格式 |
|------|------|------|----------|----------|
| POST | `/api/auth/register` | 用户注册 | `{username, password}` | `{token, user}` |
| POST | `/api/auth/login` | 用户登录 | `{username, password}` | `{token, user}` |
| POST | `/api/auth/logout` | 登出 | (Headers: Authorization) | `{message}` |
| GET | `/api/auth/me` | 获取当前用户 | (Headers: Authorization) | `{id, username, role}` |

### 5.2 虚拟机管理 (VM Management)

| 方法 | 路径 | 说明 | 权限 | 请求参数 | 响应格式 |
|------|------|------|------|----------|----------|
| GET | `/api/vms` | 获取虚拟机列表 | 用户/管理员 | page, limit | `{data: [...], total}` |
| GET | `/api/vms/:id` | 获取虚拟机详情 | 用户(本人)/管理员 | - | VM对象 |
| POST | `/api/vms` | 创建虚拟机 | 用户 | `{name, template_id, config?}` | VM对象 |
| GET | `/api/vms/:id/start` | 启动虚拟机 | 用户(本人)/管理员 | - | `{message, vnc_port}` |
| POST | `/api/vms/:id/stop` | 停止虚拟机 | 用户(本人)/管理员 | - | `{message}` |
| POST | `/api/vms/:id/restart` | 重启虚拟机 | 用户(本人)/管理员 | - | `{message}` |
| POST | `/api/vms/:id/suspend` | 暂停虚拟机 | 用户(本人)/管理员 | - | `{message}` |
| POST | `/api/vms/:id/resume` | 恢复虚拟机 | 用户(本人)/管理员 | - | `{message}` |
| DELETE | `/api/vms/:id` | 删除虚拟机 | 用户(本人)/管理员 | - | `{message}` |

### 5.3 模板管理 (Template Management)

| 方法 | 路径 | 说明 | 权限 | 请求参数 | 响应格式 |
|------|------|------|------|----------|----------|
| GET | `/api/templates` | 获取模板列表 | 用户/管理员 | page, limit | `{data: [...], total}` |
| GET | `/api/templates/:id` | 获取模板详情 | 用户/管理员 | - | Template对象 |
| POST | `/api/templates` | 上传模板 | 管理员 | `multipart/form-data` | Template对象 |
| PUT | `/api/templates/:id` | 更新模板 | 管理员 | `{name, description, ...}` | Template对象 |
| DELETE | `/api/templates/:id` | 删除模板 | 管理员 | - | `{message}` |
| GET | `/api/templates/:id/download` | 下载模板文件 | 用户(有权限) | - | 文件流 |

### 5.4 用户管理 (User Management) - 管理员专用

| 方法 | 路径 | 说明 | 请求参数 | 响应格式 |
|------|------|------|----------|----------|
| GET | `/api/users` | 获取用户列表 | page, limit | `{data: [...], total}` |
| GET | `/api/users/:id` | 获取用户详情 | - | User对象 |
| PUT | `/api/users/:id` | 更新用户信息 | `{username, role, ...}` | User对象 |
| DELETE | `/api/users/:id` | 删除用户 | - | `{message}` |

### 5.5 错误响应格式

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human readable error message",
    "details": {} // Optional additional details
  }
}
```

---

## 6. QEMU集成方案

### 6.1 QEMU命令构建器

```rust
// 典型的ARM虚拟机启动命令
qemu-system-aarch64 \
    -machine virt \
    -cpu cortex-a72 \
    -m 2048 \
    -smp 2 \
    -drive file=/path/to/vm.qcow2,if=none,id=drive0 \
    -device virtio-blk,drive=drive0 \
    -netdev user,id=net0,hostfwd=tcp::2222-:22 \
    -device virtio-net,netdev=net0 \
    -nographic \
    -daemonize
```

### 6.2 关键参数说明

| 参数 | 说明 | 示例值 |
|------|------|--------|
| -machine | 虚拟机类型 | virt (ARM通用虚拟平台) |
| -cpu | CPU型号 | cortex-a72 |
| -m | 内存大小 | 2048 (MB) |
| -smp | 虚拟CPU数量 | 2 |
| -drive file | 磁盘镜像路径 | /path/to/vm.qcow2 |
| -netdev user | 网络模式（NAT） | hostfwd用于端口转发 |
| -nographic | 无图形界面 | - |
| -daemonize | 后台运行 | - |

### 6.3 QEMU管理接口设计

```rust
pub trait QemuManager {
    fn new_instance(config: VMConfig) -> Result<QemuInstance, Error>;
    fn start(&self, instance: &QemuInstance) -> Result<(), Error>;
    fn stop(&self, instance: &QemuInstance) -> Result<(), Error>;
    fn get_status(&self, instance: &QemuInstance) -> Result<VMStatus, Error>;
    fn get_vnc_port(&self, instance: &QemuInstance) -> Result<u16, Error>;
    fn get_process_pid(&self, instance: &QemuInstance) -> Result<Option<u32>, Error>;
}
```

### 6.4 虚拟机状态映射

| 系统状态 | QEMU状态 | 说明 |
|----------|----------|------|
| running | 进程运行中 | 虚拟机正在运行 |
| stopped | 进程已终止 | 虚拟机已停止 |
| paused | 进程暂停中 | 虚拟机已暂停 |
| suspended | - | 虚拟机已挂起（需要支持savevm） |

---

## 7. 实现阶段规划

### 7.1 第一阶段：项目初始化 (Week 1)

#### 7.1.1 Rust后端项目初始化
- 创建Rust项目结构
- 配置Cargo.toml依赖
  - axum (Web框架)
  - sea-orm (ORM)
  - tokio (异步运行时)
  - jsonwebtoken (JWT)
  - bcrypt (密码哈希)
  - multipart (文件上传)
- 配置日志系统

#### 7.1.2 Vue 3前端项目初始化
- 使用Vite创建Vue 3项目
- 配置TypeScript
- 安装必要依赖
  - vue-router
  - pinia
  - axios
  - element-plus (UI组件库)
- 配置开发环境

#### 7.1.3 数据库初始化
- 配置Sea-ORM连接SQLite
- 创建实体定义
- 编写数据库迁移脚本

### 7.2 第二阶段：后端核心 (Week 2)

#### 7.2.1 用户认证模块
- 实现用户注册接口
- 实现用户登录接口（JWT签发）
- 实现JWT认证中间件
- 实现用户信息查询接口

#### 7.2.2 模板管理模块
- 设计模板存储方案
- 实现模板文件上传（multipart）
- 实现模板CRUD接口
- 实现模板列表查询

#### 7.2.3 QEMU集成层
- 设计QEMU命令构建器
- 实现QEMU进程管理
- 实现虚拟机状态查询
- 实现VNC端口自动分配

### 7.3 第三阶段：虚拟机管理 (Week 3)

#### 7.3.1 虚拟机CRUD接口
- 实现虚拟机创建（基于模板）
- 实现虚拟机列表查询（带权限控制）
- 实现虚拟机详情查询
- 实现虚拟机删除

#### 7.3.2 生命周期管理
- 实现虚拟机启动接口
- 实现虚拟机停止接口
- 实现虚拟机重启接口
- 实现虚拟机状态同步

#### 7.3.3 权限控制
- 实现用户只能管理自己的虚拟机
- 管理员可以管理所有虚拟机
- 实现角色检查中间件

### 7.4 第四阶段：前端开发 (Week 4)

#### 7.4.1 基础架构
- 配置路由
- 配置状态管理
- 配置API客户端
- 实现通用组件

#### 7.4.2 认证页面
- 实现登录页面
- 实现注册页面
- 实现Token存储和刷新
- 实现路由守卫

#### 7.4.3 虚拟机管理页面
- 实现虚拟机列表页面
- 实现虚拟机操作按钮
- 实现创建虚拟机表单
- 实现虚拟机详情页面

#### 7.4.4 模板管理页面
- 实现模板列表页面
- 实现模板上传组件
- 实现模板使用界面

#### 7.4.5 用户管理页面（管理员）
- 实现用户列表页面
- 实现用户编辑功能

### 7.5 第五阶段：测试与优化 (Week 5)

#### 7.5.1 功能测试
- 编写后端单元测试
- 编写集成测试
- 前端功能测试
- 端到端测试

#### 7.5.2 错误处理完善
- 完善错误响应格式
- 添加全局错误处理
- 实现错误日志记录

#### 7.5.3 性能优化
- 数据库查询优化
- API响应优化
- 前端加载优化

#### 7.5.4 文档编写
- 完善README
- 编写API文档
- 编写部署指南

---

## 8. 开发规范

### 8.1 代码规范

#### 8.1.1 Rust代码规范
- 遵循Rust RFC标准
- 使用cargo clippy检查
- 文档注释所有公共API
- 编写单元测试

#### 8.1.2 TypeScript代码规范
- 遵循ESLint配置
- 严格类型检查
- 组件使用Composition API
- 统一的命名规范

### 8.2 Git工作流

#### 8.2.1 分支策略
- main: 主分支（稳定版本）
- develop: 开发分支
- feature/*: 功能分支
- hotfix/*: 紧急修复分支

#### 8.2.2 提交规范
- feat: 新功能
- fix: Bug修复
- docs: 文档更新
- refactor: 代码重构
- test: 测试相关
- chore: 构建/工具相关

### 8.3 API设计原则

- RESTful风格
- 版本控制（如 /api/v1/...）
- 统一的响应格式
- 适当的HTTP状态码
- 详细的错误信息

---

## 9. 部署方案

### 9.1 环境要求

#### 9.1.1 硬件要求
- CPU: 支持硬件虚拟化（Intel VT-x/AMD-V）
- 内存: 至少4GB可用内存
- 存储: 至少50GB可用空间

#### 9.1.2 软件要求
- 操作系统: Linux (推荐Ubuntu 20.04+)
- QEMU: 最新版本（支持aarch64）
- Rust: 1.70+
- Node.js: 18+

### 9.2 部署步骤

#### 9.2.1 后端部署
```bash
# 1. 克隆代码
git clone <repository-url>
cd VMManger/backend

# 2. 构建项目
cargo build --release

# 3. 配置环境变量
cp .env.example .env
# 编辑.env文件

# 4. 运行迁移
cargo run --release -- migrate

# 5. 启动服务
cargo run --release -- serve
```

#### 9.2.2 前端部署
```bash
# 1. 进入前端目录
cd VMManger/frontend

# 2. 安装依赖
npm install

# 3. 构建生产版本
npm run build

# 4. 部署到Web服务器
# 如Nginx、Apache等
```

### 9.3 Nginx配置示例

```nginx
server {
    listen 80;
    server_name your-domain.com;

    # 前端静态文件
    location / {
        root /var/www/vm-manager/dist;
        try_files $uri $uri/ /index.html;
    }

    # 后端API代理
    location /api/ {
        proxy_pass http://localhost:8080;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

---

## 10. 附录

### 10.1 依赖版本参考

#### 10.1.1 Rust依赖
```toml
[dependencies]
axum = "0.7"
sea-orm = "0.12"
tokio = "1.28"
jsonwebtoken = "9.0"
bcrypt = "0.15"
multipart = "0.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tracing = "0.1"
```

#### 10.1.2 Node依赖
```json
{
  "dependencies": {
    "vue": "^3.4",
    "vue-router": "^4.2",
    "pinia": "^2.1",
    "axios": "^1.6",
    "element-plus": "^2.5"
  },
  "devDependencies": {
    "typescript": "^5.3",
    "vite": "^5.0",
    "@vitejs/plugin-vue": "^5.0"
  }
}
```

### 10.2 常见问题

**Q1: 如何在x86上运行ARM虚拟机？**
A: 使用QEMU的user模式或系统模式。对于完整的ARM系统模拟，需要使用qemu-system-aarch64。

**Q2: 虚拟机性能如何优化？**
A: 可以使用KVM加速（需要启用Nested Virtualization），或者使用VirtIO设备驱动。

**Q3: 如何访问虚拟机的图形界面？**
A: QEMU默认支持VNC连接，可以使用VNC客户端连接到虚拟机。

**Q4: 如何配置虚拟机的网络？**
A: 默认使用NAT模式，可以通过hostfwd参数进行端口转发。如需更复杂的网络配置，可以使用tap模式。

### 10.3 参考资源

- [QEMU Documentation](https://www.qemu.org/docs/master/)
- [Axum Web Framework](https://docs.rs/axum/latest/axum/)
- [Sea-ORM](https://www.sea-ql.org/SeaORM/)
- [Vue 3 Documentation](https://vuejs.org/)
- [Rust JWT Book](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/)

---

## 11. 变更日志

| 版本 | 日期 | 修改内容 | 作者 |
|------|------|----------|------|
| 1.0 | 2024-02-03 | 初始版本 | - |

---

*文档创建时间: 2024-02-03*
*项目路径: /Users/xiliangma/work/code/VMManger*
