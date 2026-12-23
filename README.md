# QuotaRim · 额界

在 Windows 10/11 屏幕边缘查看 GPT / Codex 和 Antigravity 剩余额度、DeepSeek 钱包余额与 OpenAI API 月消费。鼠标靠近边栏展开面板，移开即收起。只有主动添加的服务才会显示和刷新。

**[下载 Windows x64 版](https://github.com/zhangjiale-zjl/quota-rim/releases/latest)** · [添加服务](#添加与隐藏服务) · [自行构建](#构建与验收) · [MIT 许可证](LICENSE)

<p>
  <img src="docs/screenshots/overview.png" width="348" alt="全量面板，含两项订阅的周剩余额度和两项 API 金额">
  <img src="docs/screenshots/segmented.png" width="348" alt="工业哑光主题，含 5 小时与每周剩余额度以及 API 预算条">
</p>

截图来自隔离桌面测试，读数为模拟数据。

## 快速开始

1. 从 [GitHub Releases](https://github.com/zhangjiale-zjl/quota-rim/releases) 下载 `windows-x64-setup.exe` 结尾的安装包，或将 `windows-x64.zip` 压缩包完整解压，运行 `quota-rim.exe`。两种方式都需要 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。
2. 启动后将鼠标移到屏幕右侧的细边栏，点击「添加订阅或 API」。也可以右键点击系统托盘图标，打开「设置…」。
3. 选择要监控的服务并连接账号或配置 API 凭据，点击「保存并刷新」。压缩包版与安装版共用当前 Windows 用户的设置和凭据。

发布页的 `SHA256SUMS.txt` 列出了安装包和压缩包的 SHA-256 值。可在 PowerShell 中用 `Get-FileHash -Algorithm SHA256 <下载文件路径>` 核对。

## 核心特性

- **极简默认 / 全量一键切换**：
  - **极简模式（默认）**宽 `268px`。每行展示服务商、细进度条和订阅剩余比例或 API 金额，高度随启用项数调整。
  - **订阅进度条**的有色部分表示当前窗口的剩余额度。满额时填满，使用后逐渐缩短，耗尽或限流时留空。5 小时和每周额度独立显示。OpenAI API 预算条表示本月消费占预算的比例。
  - **全量模式**宽 `348px`。默认按内容自动调整高度，上限为 `580px`。拖动面板顶部或底部中央的短横条可设置固定高度，松手即保存，重启后继续使用。双击短横条恢复自动高度。
  - 手动高度范围为 `148–960px`，显示时还受当前屏幕工作区限制。换到较小屏幕时暂时缩短面板，保留已保存的高度。内容超高时仅中间列表滚动。
- **边缘胶囊和贴边动效**
  - 收起态仅显示 **`8×49px`** 边缘胶囊和 `3×5px` 状态灯。`10×60px` 鼠标感应区内，胶囊周围保持透明。
  - 悬停 `100ms` 后，面板以胶囊中心为锚点，整块淡入并在 `190ms` 内从 96.5% 等比放大到原尺寸。标题、读数和进度条同步出现。
  - 光标移出时立即开始 `120ms` 的收起过渡。中途移回可从当前进度继续展开。启用系统减少动效时直接切换。
- **5 款纯材质主题与可扩展 JSON 契约（`QuotaRimTheme` v1）**：
  - 内置 **液态玻璃（默认）**、**雾面瓷霜**、**工业哑光**（零模糊硬朗实色 + 分格条）、**瑞士白陶**（纯实色 + 极细线）、**曜石纯黑** 5 套纯材质预设；
  - 可在设置窗实时微调模糊度、透明度、倒角（`4–18px`）、进度条形态与强调色，或将自定义 `.json` 主题放入 `%APPDATA%\QuotaRim\themes\`（支持面板内一键导出/导入）免改代码扩展新主题。
- **原生最高 125Hz 拖拽、全域右键菜单与控制中心**：
  - 边缘条与悬浮窗空白区/顶栏均支持 Win32 原生最高 125Hz 拖拽与跨屏左右边缘磁吸，悬停保持默认箭头、拖拽时变为手型；
  - 右键点击悬浮窗或边缘条，打开跟随深浅主题的快捷菜单。顶栏可切换极简与全量、刷新、复制摘要和钉选。进入「服务与 API」可直接启停服务，进入「外观与材质」可切换主题。快捷菜单和系统托盘的「设置…」都打开控制中心的「服务与 API」页。
  - 控制中心默认 `880×640`，最小 `720×520`。「服务与 API」支持搜索、分类和单项配置，全局代理固定在列表底部。
  - 「显示与偏好」支持自由拖拽排序、订阅优先、API 优先、名称 A–Z、按紧缺度自动置顶和还原默认。「外观与材质」可在白底窗口、深色 IDE、彩绘桌面上预览悬浮窗。
  - 支持自定义刷新周期（`1m / 3m / 5m / 10m` 与自定义分钟）、时区自动识别中英文、全局快捷键 `Alt+Shift+Q`、全屏游戏/视频自动隐身与开机静默自启。

## 添加与隐藏服务

从悬浮窗进入「控制中心 → 服务与 API」。选中订阅，点击「添加订阅」或开启开关，再选择连接方式。API 服务可以直接填写密钥或选择系统环境变量。点击「保存并刷新」后，边栏、面板和托盘摘要只展示选中的服务，后台也只刷新这些服务。

- **GPT / Codex**。安装[官方 Codex CLI](https://learn.chatgpt.com/docs/cli)。「使用本机已有账号」检查 Codex 的 ChatGPT 登录。「使用 ChatGPT 登录」打开系统浏览器，使用独立的 `%APPDATA%\QuotaRim\codex` 配置目录。该目录的登录状态由 Codex 管理。登录后可选择「登录其他 ChatGPT 账号」或切回本机账号。
- **Antigravity**。安装[官方 Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) 1.5.22 或更新版本。Windows 默认目录为 `%LOCALAPPDATA%\agy\bin`。使用 `agy --version` 可核对安装。「使用本机已有账号」检查当前登录。「使用 Google 登录」启动官方授权。账号与 Antigravity CLI 共用，切换账号前需在官方客户端退出。
- **高级设置**。手动路径默认折叠。Codex 的自定义凭据文件优先于账号选择。重新连接账号成功后，草稿清空手动路径。Antigravity 可指定 CLI 绝对路径并测试连接。

Codex 和 Antigravity 登录最长等待 3 分钟。取消、切换服务或离开服务页会结束登录等待。

快捷菜单里的服务开关立即保存，控制中心里的修改在点击「保存并刷新」后生效。关闭服务会隐藏该项并停止刷新，已保存的路径和凭据仍可复用。清除密钥请使用单独的移除按钮。「重置排序」只调整顺序。电脑上已有的登录、环境变量和 CLI 仅在对应服务主动启用后参与采集。

## 数据源与安全存储

| 数据源 | 接入方式 | 展示内容 |
| :--- | :--- | :--- |
| GPT / Codex | [Codex App Server](https://learn.chatgpt.com/docs/app-server) 的账号与额度方法。手动文件模式或本机未安装 CLI 时可使用 Codex 凭据文件 | 额度窗口、重置倒计时、套餐及可用积分 |
| Antigravity | [官方 CLI](https://antigravity.google/docs/cli/commands/usage/) 的 `agy usage --json` | 按最紧张模型组汇总，全量模式可展开模型组 |
| DeepSeek API | 普通 API Key（`GET /user/balance`） | CNY / USD 钱包总额、充值/赠送拆解与预警阈值 |
| OpenAI API | 只读 Billing/Usage 权限的 Organization Admin API Key（`GET /v1/organization/costs`） | UTC 当月累计消费、今日增量与可选月预算水位 |

### 选择 API 凭据来源

在「控制中心 → 服务与 API」中选择 DeepSeek 或 OpenAI。每个服务独立选择凭据来源，默认使用 **凭据管理器**。该模式下，QuotaRim 通过 `keyring` 将密钥加密保存到 Windows 凭据管理器，服务名为 `QuotaRim`。

使用 **系统环境变量** 时，按以下步骤配置。

1. 在 Windows「系统属性 → 高级 → 环境变量」中创建用户变量或系统变量，在 Windows 中填写密钥值。
2. 在 QuotaRim 中选择「系统环境变量」，只填写变量名。DeepSeek 默认使用 `DEEPSEEK_API_KEY`，OpenAI 默认使用 `OPENAI_ADMIN_KEY`。可以改用自定义名称，长度为 1–128 个字符，只允许英文字母、数字和下划线，首字符不能是数字。
3. 点击「保存并刷新」。已检测到的变量显示脱敏后缀。若提示「未检测到变量」，请核对变量名和值后刷新。检测到变量仅表示存在非空值，密钥权限以服务返回的结果为准。

QuotaRim 依次读取当前进程、Windows 当前用户和系统环境中的非空值。进程中没有同名值时，新建的 Windows 变量无需重启即可检测。若进程已继承同名旧值，更新后需要重新启动 QuotaRim 并确保启动环境已更新。

非敏感偏好保存在 `%APPDATA%\QuotaRim\config.toml`（见 [default_config.toml](configs/default_config.toml)）。环境变量模式只保存来源和变量名，QuotaRim 不保存变量值，也不会回退到凭据管理器。切换来源会保留已加密保存的密钥，可在凭据管理器模式下单独移除。

## 启动与资源控制

- 同一 Windows 会话中只启动一个实例。主界面注册事件并读取状态后，后台才开始采集。配置文件损坏时，应用保留文件、暂停采集并显示警告。
- 启用的数据源按各自的到期时间刷新，重复请求合并处理。切换采集配置会取消正在执行的旧任务。所有数据源禁用时，调度器等待新请求。
- 单个数据源超时 8 秒，单次 HTTP 响应与每个 CLI 进程的输出各限 1 MiB。Codex 和 Antigravity 的后台命令通过 Windows Job Object 限制为每棵进程树 4 个进程和 256 MiB 提交内存。
- 主面板折叠 15 秒后，支持该功能的 WebView2 运行时进入 LOW 内存目标。资源限制与验收范围见[设计文档](docs/design_proposal.md)。

## 设计文档与交互原型

- 总体方案与架构设计：[docs/design_proposal.md](docs/design_proposal.md)
- UI v2 视觉规范与 `QuotaRimTheme` v1 契约：[docs/theme_and_ui_v2_spec.md](docs/theme_and_ui_v2_spec.md)
- 可交互前端原型：[docs/ui_design_v2.html](docs/ui_design_v2.html)

## 构建与验收

在 Windows 10/11 上安装 WebView2 Runtime、Node.js 22.12+、Rust MSVC 工具链、MSVC C++ 生成工具和 Windows SDK。在仓库根目录执行以下命令。

```powershell
npm ci
.\scripts\check.ps1
# 常规检查和全部后台桌面用例
.\scripts\check.ps1 -E2E
# 额外运行 120 秒静置检查，每 2 秒检测一次主线程响应
.\scripts\check.ps1 -Soak -E2E
# 使用独立 MSVC 工具目录
.\scripts\check.ps1 -MsvcRoot "<path-to-msvc-version-dir>" -E2E
# 构建 Windows x64 安装包、免安装压缩包和校验文件
.\scripts\release.ps1
```

常规检查包含规范审计、Svelte/TS 类型检查、Vitest、Vite 生产构建、Rust 格式检查、Clippy、工作区测试和 Windows 构建。默认生成 `target\debug\quota-rim.exe`。启动时可传入 `--settings=agy` 直接查看该服务设置。

发布脚本使用 Rust x64 MSVC 工具链和项目内的 Tauri CLI。首次打包需要联网下载 NSIS 工具。成品与校验文件位于 `output\release\`。QuotaRim 使用 [MIT 许可证](LICENSE)。第三方组件的来源和许可证见安装目录或压缩包中的 `THIRD-PARTY-NOTICES.txt`。

### 后台桌面端到端测试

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

用例定义见 [tests/desktop/cases.cjs](tests/desktop/cases.cjs)。窗口、IPC、调度、协议解析和配置读写沿用应用代码。HTTP 请求发往回环地址，CLI 使用固定测试脚本，凭据库和开机启动状态仅在测试进程内生效。真实账号、系统托盘、全局快捷键与多显示器物理拖拽需另行验收。
