# QuotaRim 开发指南

[项目首页](../README.md) · [使用指南](usage.md) · [架构设计](design_proposal.md) · [界面与主题规范](theme_and_ui_v2_spec.md) · [交互原型](ui_design_v2.html)

## 准备环境

在 Windows 10/11 x64 上安装 WebView2 Runtime、Node.js 22.12 或更新版本、Rust MSVC 工具链、MSVC C++ 生成工具和 Windows SDK。检查脚本需要 Rust 的 rustfmt 和 Clippy 组件。

在仓库根目录打开 PowerShell，按锁文件安装依赖，然后执行常规检查。

```powershell
npm ci
.\scripts\check.ps1
```

[检查脚本](../scripts/check.ps1)依次执行规范审计、Svelte 和 TypeScript 类型检查、Vitest、Vite 生产构建、Rust 格式检查、Clippy、工作区测试和 Windows 构建。可执行文件位于 `target\debug\quota-rim.exe`。启动参数 `--settings=agy` 可直接打开 Antigravity 设置。

## 单项检查

| 目标 | 命令 |
| --- | --- |
| 源码审计 | `node scripts/audit.mjs` |
| Svelte 和 TypeScript | `npm run check` |
| 前端单元测试 | `npm test -- --maxWorkers=2` |
| 前端生产构建 | `npm run build` |
| Rust 格式 | `cargo fmt --all -- --check` |
| Rust 静态检查 | `cargo clippy --locked --workspace --all-targets -- -D warnings` |
| Rust 工作区测试 | `cargo test --locked --workspace` |
| Windows 调试构建 | `cargo build --locked --manifest-path src-tauri/Cargo.toml` |

Tauri 嵌入 `dist` 中的前端资源。在干净工作区单独执行桌面端 Rust 检查或构建之前，先运行 `npm run build`。

## 完整回归

```powershell
# 常规检查和全部后台桌面用例
.\scripts\check.ps1 -E2E

# 隐藏窗口静置 120 秒，每 2 秒检查一次主线程响应
.\scripts\check.ps1 -Soak -E2E

# 指定独立 MSVC 工具目录
.\scripts\check.ps1 -MsvcRoot "<path-to-msvc-version-dir>" -E2E
```

## 后台桌面端到端测试

首次单独运行前执行 `npm ci`。测试通过 Playwright 连接应用内的 WebView2，使用独立的 Windows 桌面，保持当前桌面和输入焦点。每个用例独享临时偏好目录、WebView2 配置和本地服务。创建隔离桌面失败时，测试直接报错退出。

```powershell
npm run test:e2e -- --list
npm run test:e2e
npm run test:e2e -- --case rail --case settings
npm run test:e2e -- --case full-fit --case short-fit
npm run test:e2e -- --case subscription-bars
npm run test:e2e -- --case height-memory --case height-limits
npm run test:e2e -- --no-build --case cancellation
npm run test:e2e -- --case codex-accounts --case agy-accounts
npm run test:e2e -- --case source-migration
# 可选。使用已安装的官方 Codex 和空白临时配置验证未登录响应
cargo test --locked --workspace --test providers codex_app_server_reports_a_signed_out_isolated_profile -- --ignored --exact
```

默认构建前端和 Rust 测试宿主。完成一次桌面测试构建后，`--no-build` 可以复用本机的宿主。改动前端或 Rust 代码后需重新构建。用例串行运行，失败时退出码非零。每次运行在 `output/e2e/<时间戳>-<进程号>/` 下写入逐项 JSON 报告，失败时为仍可访问的窗口保存截图。

| 用例 | 验收内容 |
| --- | --- |
| `startup` | 启动后静置 16 秒，检查单窗口、零采集、展开和进入设置 |
| `codex-accounts` | 已有账号与独立登录、脱敏、切换、重启恢复和断开后停止查询 |
| `agy-accounts` | 登录状态、Google 授权、CLI 路径测试、模型组与双时间窗口 |
| `connection-errors` | 未登录、异常授权地址、授权失败、取消、手动文件及窗口权限 |
| `login-lifecycle` | 单次授权互斥、超时和关闭设置窗口后的进程释放 |
| `missing-clients` | 客户端缺失时提供固定官方安装说明链接 |
| `source-migration` | 迁移服务目录后保留现有选择和顺序，重启后只查询启用的服务 |
| `rail` | 悬停展开时贴边、收起逐帧检查边栏、钉选和减少动态效果 |
| `motion` | 四服务全量面板的布局次数、动画帧间隔、贴边偏移、透明度衔接、快速划过和收起中途折返 |
| `full-fit` | 四卡周额度、模型组展开与收起、长列表滚动、模式切换、刷新后高度和 Windows 命中区域 |
| `subscription-bars` | 实测三种主题下订阅双轨填充比例，核对满额、耗尽、限流、极简和设置读数及 API 预算条 |
| `short-fit` | 单卡和空状态按内容收紧，上下贴边及关闭右键菜单后恢复命中区域 |
| `height-memory` | 未钉选状态拖动、松手保存、收起重开、切换模式和重启后恢复、取消拖动及双击重置 |
| `height-limits` | 底部停靠向上调整、可用工作区及最大高度限制、最小高度与滚动 |
| `rail-paint` | 浅色右侧与深色左侧各展开收起三次，保存 WebView2 透明截图，检查胶囊外的像素和原生窗口样式 |
| `menu` | 从边缘条和悬浮窗右键打开菜单，检查服务启停、切换主题、钉选、窗口恢复、设置落页与非法操作拒绝 |
| `settings` | 首屏可见耗时、三个设置页、复用、关闭与重新打开 |
| `services` | 仅主动添加 GPT，重启恢复，关闭并重启后手动刷新无请求 |
| `credentials` | DeepSeek 余额、关闭保留密钥、重新启用、移除密钥 |
| `environment` | OpenAI 环境变量名校验、账单、凭据值隔离和重启恢复 |
| `preferences` | 主题、停靠边和显示模式跨窗口同步及持久化 |
| `cancellation` | GPT 请求挂起时展示 Antigravity，关闭 GPT 后服务端确认请求取消 |
| `catalog` | Antigravity 命令诊断、API 优先、重置排序和展开模型池 |
| `recovery` | 损坏配置启动警告、保留文件和暂停采集 |

用例定义见 [cases.cjs](../tests/desktop/cases.cjs)、[fit.cjs](../tests/desktop/fit.cjs) 和 [quota.cjs](../tests/desktop/quota.cjs)。窗口、IPC、调度、协议解析和配置读写沿用应用代码。HTTP 请求发往回环地址，CLI 使用固定测试脚本，凭据库和开机启动状态仅在测试进程内生效。真实账号、系统托盘、全局快捷键与多显示器物理拖拽需另行验收。

## 发布 Windows x64 版

确认 [package.json](../package.json)、[Tauri 配置](../src-tauri/tauri.conf.json) 和两个 Rust 包的版本一致，锁文件已同步。完成回归后运行发布脚本。

```powershell
.\scripts\release.ps1
```

[发布脚本](../scripts/release.ps1)使用 Rust x64 MSVC 工具链和项目内的 Tauri CLI。首次打包需要联网下载 NSIS 工具。发布文件位于 `output\release\`。

| 文件 | 内容 |
| --- | --- |
| `QuotaRim-v<版本>-windows-x64-setup.exe` | 当前用户安装包 |
| `QuotaRim-v<版本>-windows-x64.zip` | 免安装压缩包 |
| `SHA256SUMS.txt` | 两个下载文件的 SHA-256 校验值 |

安装包和压缩包均包含项目的 [MIT 许可证](../LICENSE) 及 `THIRD-PARTY-NOTICES.txt`。[许可清单脚本](../scripts/release-notices.mjs)收集 Windows 目标的 Rust 依赖与前端发行包所用组件的许可文本。

## 数据来源

| 服务 | 查询方式 |
| --- | --- |
| GPT / Codex | [Codex App Server](https://learn.chatgpt.com/docs/app-server) 的账号和额度方法，手动文件模式使用指定凭据 |
| Antigravity | [官方 CLI](https://antigravity.google/docs/cli/commands/usage/) 的 `agy usage --json` |
| DeepSeek API | `GET /user/balance` |
| OpenAI API | `GET /v1/organization/costs` |

## 启动与资源控制

- 同一 Windows 会话中只启动一个实例。主界面注册事件并读取状态后，后台才开始采集。配置文件损坏时，应用保留文件、暂停采集并显示警告。
- 启用的数据源按各自的到期时间刷新，重复请求合并处理。切换采集配置会取消正在执行的旧任务。所有数据源禁用时，调度器等待新请求。
- 单个数据源超时 8 秒，单次 HTTP 响应与每个 CLI 进程的输出各限 1 MiB。Codex 和 Antigravity 的后台命令通过 Windows Job Object 限制为每棵进程树 4 个进程和 256 MiB 提交内存。
- 主面板折叠 15 秒后，支持该功能的 WebView2 运行时进入 LOW 内存目标。资源限制与验收范围见[设计文档](design_proposal.md)。
