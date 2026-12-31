# fox-server

[![Build](https://github.com/GukashaRe/fox-server/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/GukashaRe/fox-server/actions/workflows/build.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-blue.svg)](LICENSE)

`fox-server` 是用于辅助构建 **GukashaService-linux** 的服务端仓库。它为 GukashaService-linux 提供基于 Rust / Actix Web 的 QQ 群黑名单服务、PostgreSQL 数据迁移，以及配套的 Linux release 构建流水线。

> 本仓库聚焦于服务端实现与 Linux 构建产物，不是 GukashaService-linux 的完整集成或发行仓库。GukashaService-linux 的集成、部署与发行工作应在本仓库产出的接口和二进制基础上进行。

> [!IMPORTANT]
> **使用范围说明**
>
> 本项目由作者专门用于辅助构建自己的 **GukashaService-linux** 服务器后端。它不是面向公众的通用服务端产品或开箱即用发行版，作者**不推荐**其他个人或组织直接部署或将其用于其他项目，也不承诺提供安装、部署、兼容性、安全或其他支持。
>
> 本说明仅表达项目定位、维护范围和使用建议，**不构成对 AGPL-3.0 所授予权利的额外限制**。本项目仍按 [AGPL-3.0-only](LICENSE) 授权，任何人都可以依照许可证条款使用、修改和分发本项目；自行使用、部署或修改产生的风险由使用者自行承担。

## 功能

- **QQ 群黑名单查询**：通过 `GET /api/get_blacklist` 按 QQ 号查询群黑名单记录。
- **QQ 群黑名单写入**：通过 `POST /api/add_blacklist_user` 校验访问令牌并写入群黑名单。
- **数据库自动迁移**：服务启动时自动执行 `migrations/` 中尚未应用的 SQLx 迁移。
- **客户端 IP 记录**：`GukashaService` 中间件优先读取 `X-Forwarded-For` 的首个地址，否则使用连接的对端地址。
- **CI 自动构建**：GitHub Actions 使用最新稳定版 Rust 运行测试并构建 Linux release 二进制，同时缓存 Cargo 依赖与编译产物。
- **路由注册防遗漏**：所有路由统一在 `api_interface::configure` 中注册，测试会检查路由处理函数是否全部登记。

## 技术栈

| 组件 | 说明 |
| --- | --- |
| 语言 | Rust（edition 2024，stable 工具链） |
| Web 框架 | Actix Web 4 + actix-cors |
| 数据库 | PostgreSQL + SQLx（自动迁移） |
| 运行时 | Tokio |
| 日志 | env_logger / log |
| CI | GitHub Actions + `Swatinem/rust-cache` |

## 目录结构

```text
.
├─ .github/workflows/build.yml   # release 构建、缓存与产物上传
├─ migrations/                   # PostgreSQL 迁移脚本（启动时自动执行）
├─ scripts/
│  └─ win10-msvc-workaround.ps1  # Windows 10 下绕过 MSVC D8050 的 PowerShell 脚本
├─ src/
│  ├─ main.rs                    # 程序入口：读取配置、连接数据库、启动 HTTP 服务
│  ├─ api_interface/             # API 处理函数、请求响应结构、统一路由注册入口
│  ├─ middleware/mod.rs          # GukashaService 中间件（记录客户端 IP）
│  └─ utils/                     # IP 提取、状态码等工具
├─ build.rs                      # migrations 变化时重编；Windows 下调用 Win10 MSVC 检查脚本
├─ Cargo.toml / Cargo.lock       # 依赖与锁定版本
├─ LICENSE                       # AGPL-3.0 许可证全文
└─ README.md
```

## 环境要求

- 最新稳定版 Rust（包含 `cargo`）
- 可访问的 PostgreSQL 数据库
- Linux 构建产物由 GitHub Actions 的 `ubuntu-latest` runner 生成

服务默认只监听 `127.0.0.1:9090`。如需从其他主机访问，请通过本机反向代理转发，或自行调整 `src/main.rs` 中的绑定地址。

## 配置

在项目根目录创建 `.env` 文件，至少提供 `DATABASE_URL`：

```dotenv
DATABASE_URL=postgres://user:password@127.0.0.1:5432/fox_server
```

- `DATABASE_URL` 为必填项，缺失时服务会直接退出。
- 服务启动时的 `dotenvy::dotenv().unwrap()` 要求根目录存在 `.env` 文件。
- `.env` 已被 `.gitignore` 忽略，请勿提交数据库凭据。

## 本地运行

```bash
# 1. 准备 PostgreSQL 数据库，并写好 .env

# 2. 构建 release 版本
cargo build --release --locked

# 3. 启动服务（会自动执行 migrations/ 中未应用的迁移）
./target/release/untitled
```

也可以直接运行：

```bash
cargo run --release --locked
```

### Windows 10 / VS 2026 的 MSVC D8050 绕过

在 Windows 10 上使用 VS 2026（MSVC 14.52）时，Cargo 编译 C 依赖可能遇到 `cl.exe` 的 `D8050 ... c1.dll ... debug records` 错误。仓库已在 `Cargo.toml` 中为第三方依赖关闭调试信息：

```toml
[profile.dev.package."*"]
debug = 0
```

该配置在依赖编译前自动生效，普通 `cargo test --locked` 和 `cargo build --locked` 无需额外操作。`build.rs` 会在 Windows 上自动调用 PowerShell 脚本的 `-Check` 模式，如果这项配置丢失会给出 Cargo 警告。

如果仍需要显式关闭本次 dev/test 构建的全部调试信息，可以使用 PowerShell 包装脚本：

```powershell
.\scripts\win10-msvc-workaround.ps1 test --locked
.\scripts\win10-msvc-workaround.ps1 build --release --locked
```

脚本会为本次 Cargo 进程设置 `CARGO_PROFILE_DEV_DEBUG=0`。注意：`build.rs` 在依赖之后运行，子进程设置的环境变量不会回传给父 Cargo，所以环境变量绕过必须在 Cargo 启动前设置；`build.rs` 中的调用只负责检查与提醒。

## 接口

### `GET /api/get_blacklist`

按 QQ 号查询群黑名单记录。

```http
GET /api/get_blacklist?qq=123456789
```

命中时返回示例：

```json
{
  "code": 0,
  "message": "",
  "data": {
    "record_id": "00000000-0000-0000-0000-000000000000",
    "is_group_blacklist": true,
    "record_time": "2026-01-01T00:00:00Z"
  },
  "user_ip": "127.0.0.1"
}
```

未命中时 `code` 为 `10404`、`message` 为 `not found`、`data` 为 `null`。

### `POST /api/add_blacklist_user`

请求体结构：

```json
{
  "user_id": 123456789,
  "access_token": "your-access-token"
}
```

处理函数会校验 `access_token` 表中是否存在启用且未过期的令牌，并在通过后把 QQ 号写入 `group_blacklist`。

### 路由注册与防遗漏

所有 API 路由统一在 `src/api_interface/mod.rs` 的 `register_api_routes!` 列表中登记，由 `configure` 挂载到 `main.rs` 的 Actix 应用。

新增带 `#[get]`、`#[post]` 等路由宏的处理函数后，需要把它加入 `register_api_routes!` 列表。`cargo test --locked` 会扫描 `src/api_interface/api.rs`，如果发现某个路由处理函数没有登记，测试会直接失败并列出遗漏的函数名；CI 会在构建 release 二进制之前运行该测试。

## GitHub Actions 构建

工作流位于 [`.github/workflows/build.yml`](.github/workflows/build.yml)，仅在以下情况触发：

- 向 `main` 或 `master` 推送，并且变更涉及 `src/**`、`migrations/**`、`Cargo.toml`、`Cargo.lock`、`build.rs`、`rust-toolchain`、`rust-toolchain.toml`、`.cargo/**` 或 `.github/workflows/build.yml`
- 针对 `main` 或 `master` 创建 Pull Request，并且改动涉及上述路径
- 手动触发（`workflow_dispatch`）

仅修改 `README.md`、`LICENSE`、`.github/dependabot.yml` 等文档或配置不会触发自动构建，以节省 GitHub Actions 额度。同一分支上的新构建会取消仍在运行的旧构建。

构建流程：

1. `actions/checkout@v7.0.1` 检出代码。
2. `dtolnay/rust-toolchain@stable` 安装最新稳定版 Rust。
3. `Swatinem/rust-cache@v2.9.3` 缓存 Cargo registry / git 依赖以及 `target` 编译产物；构建失败时也保留缓存。
4. 执行 `cargo test --locked`，检查路由处理函数是否全部注册。
5. 执行 `cargo build --release --locked --timings`。
6. `actions/upload-artifact@v7.0.2` 上传 `target/release/untitled`，Artifact 名称为 `fox-server-linux-x86_64`，保留 14 天。

在仓库的 **Actions** 页面下载 `fox-server-linux-x86_64`，解压后即可得到 Linux 版服务端可执行文件 `untitled`，用于 GukashaService-linux 的构建或部署流程。

## 许可证

本项目采用 **GNU Affero General Public License v3.0（AGPL-3.0-only）** 开源。完整条款见 [LICENSE](LICENSE)，官方介绍见 [GNU AGPL-3.0 页面](https://www.gnu.org/licenses/agpl-3.0.html)。

> `AGPL-3.0-only` 表示仅适用第 3 版许可证，不自动适用未来版本。README 顶部的“使用范围说明”只是项目定位和维护建议，不是许可证的附加条款。

### 一句话理解

AGPL-3.0 是带有“网络使用”条款的强 copyleft 许可证：你可以自由使用、修改、分发，也允许商业使用和收费；但如果分发修改后的版本，或把修改后的版本作为网络服务提供给远程用户，就必须让相应接收者能够取得对应源代码，并且不能给许可证增加额外限制。

### 你可以

- 出于任何目的运行本项目，包括个人使用、内部使用、商业使用和收费服务。
- 阅读、研究、修改源代码，也可以把修改后的版本用于自己的项目或服务。
- 分发原版或修改版，并为此收取费用。
- 在遵守许可证的前提下提供付费部署、定制、维护或支持服务。
- 按照许可证条款获得贡献者提供的专利许可。

### 你必须

- 分发本项目或修改版时，附带 AGPL-3.0 许可证文本，保留原有版权和许可证声明，并标明自己做了哪些修改。
- 向接收者提供可获取 **对应源代码（Corresponding Source）** 的方式；对应源代码应包括修改后的源代码，以及生成、安装和运行该版本所需的脚本、构建文件等。
- 如果你修改了本项目，并让它通过网络向远程用户提供交互服务，必须按 AGPL-3.0 第 13 条向这些远程用户提供获取对应源代码的显著机会，通常可以直接提供源代码下载地址。
- 让接收者同样获得 AGPL-3.0 授予的权利，不能通过额外协议、EULA、README 声明或技术措施限制这些权利。

### 你不能

- 把许可证改成“禁止商用”“禁止再分发”“仅限作者使用”或“禁止他人部署”等更严格的条款；这些限制与 AGPL-3.0 冲突。
- 分发修改版却不提供对应源代码，或把修改版闭源后再分发。
- 把修改后的版本部署成网络服务、让远程用户与之交互，却不向这些用户提供获取对应源代码的机会。
- 移除或篡改版权声明、许可证文本和原作者声明。
- 把本项目当作有担保的通用产品使用；许可证不提供质量、兼容性、安全性或适用于特定用途的保证。

### AGPL 第 13 条：网络服务特别说明

这是 AGPL 与普通 GPL 最值得注意的区别：

- 只在本地运行、没有向他人分发，也没有让其他人远程与修改后的程序交互时，通常不要求公开修改内容。
- 一旦把修改后的版本作为网络服务提供给远程用户使用，就必须向这些用户提供获取对应源代码的机会。公开源代码仓库链接通常是满足方式之一，但应确保用户能取得实际运行版本的对应源代码。
- AGPL 不要求公开与项目无关的独立程序；但如果把本项目的代码合并、链接进其他程序，形成同一作品，该作品可能需要整体按 AGPL-3.0 提供源代码。具体边界需要结合代码结构判断。

### 无担保与责任限制

本项目和许可证按“现状”提供，不附带任何明示或默示担保。因使用、修改、部署本项目产生的风险由使用者自行承担；在法律允许的范围内，作者和贡献者不对直接或间接损失承担责任。许可证也不授予项目名称、商标或品牌的使用权。

### 其他说明

- 开源不等于放弃著作权，也不等于放弃收费或商业化的权利。
- “不推荐他人部署”只是维护者的使用建议，不会改变 AGPL-3.0 授予他人的权利。
- 已经按 AGPL-3.0 发布的版本无法撤回已授予接收者的权利；如果希望未来版本采用其他许可证，需要所有相关版权权利人同意后另行发布。

> 以上是帮助理解许可证的通俗说明，不构成法律意见，也不能替代 [LICENSE](LICENSE) 全文。具体权利义务以及合规判断请以许可证原文为准；涉及商业部署或争议时，建议咨询专业律师。
