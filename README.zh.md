[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

# welfare-hub-fullstack（社会企业与公益实务综合平台）

一个开源全栈 Web 应用程序，整合了 Rust（`axum`、`sqlx`）后端、HTML/JS（`vite`）前端以及 Google Apps Script 集成代码。

## 主要功能

- **预备社会企业认定与 SVI 自我诊断**：检查认定条件、模拟 SVI 指标、辅助起草商业计划书
- **收据费用合规性验证与凭证打包**：基于规则的验证，并可选择集成 Gemini API（`GEMINI_API_KEY`）
- **支援项目公告与政策资金查询**：集成公共数据门户 API（`DATA_GO_KR_API_KEY`），未配置时使用内置 JSON 回退数据
- **地区照护需求空间分析与创业团队工作区**：基于 SQLite/PostgreSQL 管理团队、赞助和志愿服务数据
- **Google 电子表格集成（`apps_script/Code.gs`）**：通过 Apps Script Web 应用自动载入诊断与验证记录

## 项目结构

```text
.
├── Cargo.toml                 # Rust 后端依赖与包配置
├── src/
│   ├── main.rs                # Axum API 服务器与路由器（如需本地 git 推送，请参考 Drive 原件）
│   └── db.rs                  # SQLite / PostgreSQL 集成层
├── migrations/
│   └── 001_init.sql           # 初始数据库架构
├── index.html                 # 前端 Web UI（如需本地 git 推送，请参考 Drive 原件）
├── package.json               # Vite 开发/构建配置
├── vite.config.ts             # /api 代理配置
├── data/                      # 内置公告与指标参考数据
├── apps_script/
│   └── Code.gs                # Google Sheets 集成脚本（需要设置 SPREADSHEET_ID）
├── .env.example               # 环境变量模板
├── LICENSE                    # Apache License 2.0
└── NOTICE                     # 版权声明
```

## 快速开始

### 1. 设置环境变量

复制 `.env.example` 创建 `.env` 文件，并填入你自己的 API 密钥和配置值。（`.env` 已包含在 `.gitignore` 中，不会提交到仓库。）

```bash
cp .env.example .env
```

主要环境变量：
- `DATA_GO_KR_API_KEY`：公共数据门户通用认证密钥（未设置时回退到内置公告数据）
- `GEMINI_API_KEY`：（可选）Gemini API 密钥（未设置时使用基于规则的分析）
- `ADMIN_EMAILS`：管理员账户邮箱列表（以逗号分隔，例如 `admin@example.com`）
- `DATABASE_URL`：默认为 `sqlite://data/social_hub.db` 处的 SQLite 数据库
- `HOST` / `PORT`：默认为 `127.0.0.1` / `3000`

### 2. 运行后端 + Web UI

```bash
cargo run
```

运行后，在浏览器中访问 `http://127.0.0.1:3000`。

### 3. 运行前端开发服务器（可选）

```bash
npm install
npm run dev
```

`vite.config.ts` 会将 `/api` 请求代理到 `http://127.0.0.1:3000`。

### 4. Google Apps Script 集成（可选）

1. 创建一个 Google 电子表格，并将 `apps_script/Code.gs` 粘贴到**扩展程序 > Apps Script**中。
2. 在**项目设置 > 脚本属性**中注册 `SPREADSHEET_ID`，或将代码中的 `YOUR_SPREADSHEET_ID_HERE` 替换为你自己的电子表格 ID。
3. 将部署为 Web 应用的 URL 输入前端设置界面即可完成连接。

## 许可证

本项目遵循 **Apache License 2.0**。详情请参阅 [LICENSE](LICENSE) 和 [NOTICE](NOTICE) 文件。
