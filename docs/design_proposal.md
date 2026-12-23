# QuotaRim — AI 订阅与 API 额度桌面边缘悬浮监控方案设计

> [QuotaRim · 额界](https://github.com/zhangjiale-zjl/quota-rim)
> **目标平台**：Windows 10 / 11，使用系统 WebView2。
> QuotaRim 是面向 Windows 的桌面边缘额度面板，按需监控 GPT 和 Antigravity 两项订阅，以及 DeepSeek 和 OpenAI 的 API 额度或账单。

---

## 一、需求拆解与核心体验指标

| 维度 | 核心诉求 | 当前实现落地方案 |
| :--- | :--- | :--- |
| **订阅监控** | 展示用户主动启用的订阅和剩余额度 | 5 小时与每周进度条按各自剩余比例填色。满额填满，耗尽或限流留空。面板提供重置倒计时、消耗速率和可展开的 Antigravity 模型组 |
| **API 监控** | DeepSeek 和 OpenAI 可分别选择凭据管理器或系统环境变量 | `QuotaProvider` 适配器按服务读取凭据。DeepSeek 展示钱包余额及充值、赠送拆分，OpenAI 展示当月 UTC 花费、今日增量与可选月预算水位 |
| **桌面边缘形态** | 左右贴边，悬停展开，移出立即收起 | **8×49px 边缘胶囊**内显示 `3×5px` 状态灯。悬停 `100ms` 后面板贴边淡入并轻微放大，`190ms` 内就位。移出后 `120ms` 内收起，折返可反向过渡。 |
| **视图与主题** | 默认极简轻量、可切全量、支持多材质预设与可扩展主题接口 | **默认极简模式（268px 单行）**，一键切换**全量模式（348px 双轨明细）**；内置 **5 套纯材质预设**（液态玻璃 / 雾面瓷霜 / 工业哑光 / 瑞士白陶 / 曜石纯黑），通过 `QuotaRimTheme` v1 JSON 接口扩展 |
| **高效操控** | 拖拽、右键快捷设置、排序、双语与快捷键 | Win32 最高 125Hz 拖拽和跨屏磁吸、悬浮窗与边缘条共用的主题快捷菜单、按需打开控制中心（`880×640`）、手动与预设排序、紧缺度置顶、时区自动中英文、全局快捷键 `Alt+Shift+Q`、位置锁定、一键复制摘要 |
| **后台与安全** | 后台静默运行、低内存、配置仅保存偏好 | 系统托盘、开机自启、全屏自动隐身、折叠 15s 后请求 WebView2 `LOW` 内存模式。API 密钥由 Windows 凭据管理器加密保存，或由用户在 Windows 环境变量中自行配置 |

---

## 二、技术选型与单窗口低内存架构

### 2.1 启动和线程边界

QuotaRim 使用 Rust、Tauri v2、Svelte 5 和 Tailwind CSS v4。Windows 会话中的命名事件保证只有一个常驻实例。程序在创建窗口前加载偏好，配置损坏时保留文件、暂停所有采集并向界面提供警告。

主窗口以隐藏、无焦点状态创建。前端注册监听器并读取初始状态后发送 `frontend_ready`，后端再执行首次采集和全屏判断。窗口显隐、定位、拖拽移动及 WebView2 内存策略都由窗口所属线程执行。文件、凭据和新建设置窗口等操作由后台线程处理。应用的 Tokio 运行时使用 2 个异步工作线程，阻塞线程池上限为 12。WebView2、系统服务与全局热键有各自的执行线程。

### 2.2 窗口与后台资源

- 日常仅启动 `main`。控制中心 `settings` 的默认尺寸为 `880×640`，最小尺寸为 `720×520`。窗口按需创建，重复打开时复用，关闭时销毁。创建隐藏窗口时并行读取主题、启动状态与显示器信息。前端在事件注册期间读取初始状态，当前页完成布局并发送 `frontend_ready` 后显示窗口。首次进入「服务与 API」才挂载详情组件并异步读取凭据状态。
- Windows 悬浮窗使用无标题栏、无系统边框的 `WS_POPUP` 工具窗口。WebView2 在展开和收起期间保持宿主尺寸与位置稳定。收起时 `SetWindowRgn` 将鼠标范围限制在贴边的 10×60 逻辑像素内，只绘制 8×49 胶囊。
- 全量面板宽 348 逻辑像素，自动高度按内容排版，上限为 580。用户拖动短横条时按 `dockYRatio` 保持边栏锚点不动。松手时通过 `set_full_panel_height` 保存偏好 `fullPanelHeight`（148–960 逻辑像素）。双击后该字段清空，恢复自动布局。切换到极简模式或更小的屏幕时保留偏好。
- 全量宿主高度取 960 逻辑像素和当前显示器工作区高度中的较小值。超出面板的内容在中间列表滚动。`ResizeObserver` 读取不受动画缩放影响的实际边框盒高度，经 `fit_panel` 同步给主窗口。面板与 Windows 裁剪区域按停靠比例分配上下余量，像素边界向外取整。打开快捷菜单时使用完整宿主，关闭后恢复最新范围。
- 面板和快捷菜单共用一个内存策略任务。支持 `ICoreWebView2_19` 的运行时在面板折叠且菜单关闭连续 15 秒后请求 LOW，展开面板或打开菜单时请求 NORMAL。低内存目标属于缓存策略，实际内存应按宿主与 WebView2 子进程分别测量。
- 折叠态只显示静态状态灯。展开时启动倒计时，危急状态动画执行三次。全屏避让启用时每 3 秒检查一次，关闭时等待设置变化。
- 拖拽按 8 ms 间隔采样，同一时刻只派发一次窗口移动。松开、读取失败或持续 30 秒时结束，按实际屏幕工作区吸附并保存位置。

---

## 三、总体系统架构设计

### 3.1 分层架构图

```mermaid
flowchart TD
    subgraph UI["UI 表现层 (Svelte 5 + Tailwind v4)"]
        Rail["微型边缘条 (8×49px, 收起态可见)"]
        Hud["悬浮 HUD (极简 268px / 全量 348px)"]
        Menu["ContextMenu.svelte · main 内的主题快捷菜单"]
        Settings["控制中心 (880×640 按需创建)"]
    end

    subgraph IPC["Tauri v2 IPC & 事件总线"]
        Cmd["Commands: bootstrap / credential_status / env_masks / vault_mask / frontend_ready / save_config / set_display_mode / set_full_panel_height / save_theme / import_theme / start_native_drag / set_context_menu / menu_action / open_settings / copy_summary / connect_subscription / cancel_connection / open_subscription_page / refresh / set_panel / fit_panel"]
        Evt["Events: quota-updated / config-changed / themes-changed / locale-changed / drag-committed / settings-tab / tray-action / close-context-menu / refresh-finished / autostart-changed / warning"]
    end

    subgraph Shell["Tauri 桌面壳层 (src-tauri)"]
        Dock["Win32 边缘停靠、最高 125Hz 原生拖拽、全屏避让、Alt+Shift+Q 热键"]
        Tray["双语原生托盘菜单、共享操作路由、低额度气泡通知"]
    end

    subgraph Core["Rust 核心引擎 (src/core)"]
        Sched["自适应轮询调度器 (SWR + 单源指数退避)"]
        Theme["声明式主题引擎 (QuotaRimTheme v1 JSON)"]
        Locale["系统时区检测与双语解析 (zh-CN / en-US)"]
        Vault["按服务读取凭据（Windows 凭据管理器或环境变量）"]
        Cfg["原子 TOML 配置持久化 (config.toml)"]
    end

    subgraph Adapters["数据源适配器层 (QuotaProvider Trait)"]
        P_GPT["GPT / Codex"]
        P_AGY["Antigravity"]
        P_DS["DeepSeek API"]
        P_OAI["OpenAI API"]
    end

    UI <--> IPC
    IPC <--> Shell
    Shell --> Core
    Sched --> Adapters
    Adapters --> Vault
    Sched --> Evt
```

### 3.2 后台采集与悬停展开/即时退出时序

```mermaid
sequenceDiagram
    participant OS as Windows 桌面 / 鼠标
    participant Dock as Edge Dock Manager (Rust)
    participant UI as Svelte 5 HUD
    participant Sched as Polling Scheduler (Rust)
    participant Prov as QuotaProvider Adapters

    UI->>Dock: bootstrap 后发送 frontend_ready
    Dock->>Sched: 允许首次采集
    Note over Sched,Prov: 后台按自定义周期（默认订阅 3m / API 5m）静默轮询
    Sched->>Prov: 并行读取已启用的数据源 (单源超时 8s)
    Prov-->>Sched: 归一化为 ProviderSnapshot (含 errorCode)
    Sched->>UI: emit("quota-updated", AppSnapshot)
    Sched->>Dock: 更新 8×49px 边缘状态灯颜色与托盘 Tooltip

    OS->>UI: 光标移入屏幕边缘 10×60px 感应区
    UI->>UI: 驻留 100ms，按最终尺寸准备面板，划出时取消
    UI->>Dock: set_panel(true)
    Dock->>UI: 保持宿主位置与尺寸，按可见面板设置鼠标区域
    opt 全量内容高度变化
        UI->>Dock: fit_panel(height)
    end
    UI->>UI: 面板与边栏交叉淡化 125ms，面板等比放大至原尺寸 190ms

    opt 距上次成功同步 > 60s
        Dock->>Sched: 触发 SWR 静默后台刷新
        Sched-->>UI: 无闪烁更新数值与进度条
    end

    OS->>UI: 光标离开悬浮窗区域（且未钉选、未拖拽、未开右键菜单）
    UI->>UI: 立即收起并同步恢复边栏 (120ms)
    UI->>Dock: 动画结束后 set_panel(false)，恢复 10×60px 命中区域
    Dock->>Dock: 折叠满 15s 调用 WebView2 SetMemoryUsageTargetLevel(LOW)
```

---

## 四、数据源接入与安全策略

| 类别 | 数据源 | 采集通道 | 核心指标与降级指引 |
| :--- | :--- | :--- | :--- |
| **订阅** | **GPT / Codex** | 本地 [Codex App Server](https://learn.chatgpt.com/docs/app-server) 通过标准输入输出处理账号和额度请求。高级设置可指定凭据文件 | 套餐、5h 与 7d 窗口、重置时间及积分。未登录时点击服务行直达对应账号设置 |
| **订阅** | **Antigravity** | 官方 CLI 1.5.22+ 的 `agy login --status`、`agy login` 和 `agy usage --json` | 按模型组配对五小时和每周窗口，汇总最紧张的组，支持测试路径 |
| **API** | **DeepSeek API** | 普通 API Key 调用 `GET https://api.deepseek.com/user/balance` | CNY/USD 钱包总余额、充值/赠送拆分、自定义预警与严重阈值 |
| **API** | **OpenAI API** | 只读 Billing/Usage 权限的 Organization Admin API Key 调用 `GET /v1/organization/costs` | UTC 当月累计花费、今日增量、可选月预算上限（如 `$50`）与预算进度条 |

### API 凭据来源

`Config.apiAuth` 按服务标识保存 `source` 和可选的 `envVar`。空映射在序列化时省略，未配置的服务默认使用 `vault`。只有 `Source::is_api()` 为真的服务可以设置此偏好。名称去除首尾空白后须匹配 `^[A-Za-z_][A-Za-z0-9_]*$` 且最长 128 个字符。`env` 模式要求名称非空。配置和偏好对象拒绝未知字段。

| 来源 | 采集和保存行为 |
| --- | --- |
| `vault` | 通过 `SecretVault` 读取密钥，使用 `keyring` 加密写入 Windows 凭据管理器的 `QuotaRim` 服务。 |
| `env` | 每次采集通过 `EnvReader` 读取指定变量。密钥由用户在 Windows 中配置。QuotaRim 只持久化来源和变量名，保留该服务已有的凭据管理器条目。 |

`SystemEnv` 先读取进程环境，再通过 [RegGetValueW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-reggetvaluew) 按顺序读取 `HKCU\Environment` 和 `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment` 的字符串或可展开字符串。读取使用有界 UTF-16 缓冲区，取首个去除首尾空白后的非空值。进程中没有同名值时，新建的 Windows 变量在下次检测或采集时生效。已继承的非空进程值始终优先。

找不到有效值时，适配器直接返回 `AuthRequired` 和 `deepseek_env_missing` 或 `openai_env_missing`，不发起 HTTP 请求，也不读取备用凭据。设置窗口的 `KeyStatus.envMasks` 仅包含检测到的服务标识和掩码。值超过四个字符时显示 `••••` 与末四个字符，较短值仅显示 `••••`。环境变量值不进入 IPC、日志或配置文件。`env_masks` 只检测已保存的变量名，`vault_mask` 在用户切回凭据管理器时读取该服务的脱敏状态。

### 安全与网络约束
- **代理管理**。网络客户端使用系统代理或无认证、无参数的 HTTP(S) 代理。关闭自动重定向。网络错误向 UI 返回固定错误码和提示。
- **刷新与退避**。刷新计划通过 Tokio watch 通道传递。通道仅保存最新计划和手动刷新计数，切换计划取消在途任务并拒绝过期结果。调度器等待最早到期时间，禁用所有来源时只等待新请求。单源首次失败等待配置周期，后续连续失败按两倍退避，封顶时间取 30 分钟和配置周期中的较大值。手动刷新重置退避。
- **外部进程**。后台命令按配置路径、PATH、官方默认安装目录定位。Windows 默认目录为 `%LOCALAPPDATA%\Programs\OpenAI\Codex\bin` 和 `%LOCALAPPDATA%\agy\bin`。显式路径无效时直接报告错误。命令以挂起模式启动，加入 Job Object 后恢复，限制每棵进程树为 4 个进程和 256 MiB 提交内存。进程结束、超时或取消时释放进程树。
- **订阅连接**。设置窗口独占一次连接操作。本机检测和连接测试超时 8 秒，Codex 和 Antigravity 登录超时 180 秒，取消和窗口关闭都会中止等待。Codex 浏览器授权仅接受官方 HTTPS 地址，协议响应与授权地址留在后端。账号提示只传脱敏邮箱。官方安装说明链接按枚举选择，前端无法传入任意地址。
- **输入限制**。单源采集超时 8 秒。HTTP 单次响应及命令输出各限 1 MiB，凭据文件 256 KiB，配置文件 64 KiB，主题文件 16 KiB。主题目录读取最多 64 个 JSON 文件。Antigravity 的模型池数量上限为 128 个。OpenAI 当月账单最多 31 页，拒绝重复游标和非有限金额。
- **保存一致性**。TOML 和主题 JSON 各自通过同目录临时文件同步后替换。偏好保存失败时尝试恢复已变更的自启动状态与凭据，向设置窗报告错误。

---

## 五、Windows 桌面边缘交互、拖拽与快捷操控

### 5.1 边缘交互状态机

```mermaid
stateDiagram-v2
    [*] --> Collapsed: 后台静默驻留 (视觉 8×49px / 命中区域 10×60px)
    Collapsed --> HoverPending: 光标进入边缘感应区
    HoverPending --> Collapsed: 100ms 内划出或开始拖拽，取消准备
    HoverPending --> Expanded: 停留 >= 100ms，贴边淡入
    Expanded --> Closing: 光标移出面板且未钉选、未拖拽、菜单关闭
    Collapsed --> Menu: 右键边缘条
    HoverPending --> Menu: 右键取消悬停计时
    Expanded --> Menu: 右键悬浮窗
    Pinned --> Menu: 右键已钉选的悬浮窗
    Menu --> Collapsed: 从边缘条打开并关闭，未钉选
    Menu --> Expanded: 从面板打开并关闭，光标仍在窗内
    Menu --> Closing: 从面板打开并在窗外关闭，未钉选
    Menu --> Pinned: 关闭时已钉选
    Closing --> Expanded: 收缩过程中光标重入（平滑打断并恢复展开）
    Closing --> Collapsed: 120ms 过渡完成，恢复边栏命中范围
    Expanded --> Pinned: 顶栏图钉或右键菜单钉选
    Pinned --> Expanded: 取消钉选
    Collapsed --> Hidden: 托盘隐藏 / 检测到全屏独占应用
    Hidden --> Collapsed: 托盘恢复 / 退出全屏
```

### 5.2 Win32 桌面级体验细节

1. **无焦点透明置顶（`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`）**：
   - 不占任务栏、悬停扫一眼额度**绝不抢占 IDE / 终端的键盘输入焦点**。
2. **原生最高 125Hz 自由拖拽与跨屏磁吸**：
   - 折叠态按住 8px 边缘条、或展开态按住悬浮窗顶栏/任意非按钮空白区均可自由上下与跨左右边缘拖动；
   - 前端采用 `setPointerCapture` + 4px 拖拽阈值防抖，触发后移交 Rust Win32 最高 125Hz `GetCursorPos` + `GetAsyncKeyState(VK_LBUTTON)` + `SetWindowPos` 原生循环，支持多显示器混合 DPI，松手自动磁吸至目标屏左/右边缘并持久化（`dockSide`、`dockYRatio`、`monitor`）；
   - **光标规范**：悬停悬浮窗与边缘条始终保持系统默认箭头，仅在按下并开始拖动时切换为抓取手型（`grabbing`）。
3. **悬浮窗与边缘条快捷菜单**
   - [ContextMenu.svelte](../src/ui/components/ContextMenu.svelte) 在 `main` 的 WebView2 内直接绘制，沿用当前主题和语言。顶栏提供极简与全量切换、刷新、复制摘要和钉选。主菜单提供位置锁定、切换停靠边、带齿轮的「设置…」、隐藏至托盘和退出。
   - 「服务与 API」和「外观与材质」在同一位置切换内容，点击「返回」回到主菜单。服务页按 `providerOrder` 列出完整目录，开关立即保存并更新采集计划。主题页列出已加载的内置和自定义主题，选中后立即应用。页尾分别进入服务与密钥管理和主题编辑。
   - `set_context_menu(true)` 解除命中区域裁剪，在工作区范围内将窗口扩至至少 `268×296` 逻辑像素。菜单打开期间暂停拖拽、移出收起和配置引发的窗口重排。`set_context_menu(false)` 按最新密度、服务数与停靠位置恢复尺寸，折叠时恢复边缘命中区。
   - 点击窗内透明背景或按 Esc 关闭菜单。Windows 在菜单打开期间每 24 ms 检查鼠标左右键和 Esc，按下鼠标时按屏幕坐标判断是否落在窗口外。窗外点击或 Esc 触发 `close-context-menu`，关闭菜单或销毁窗口即停止监听。
   - 原生系统托盘与悬浮窗菜单共用 `menu::dispatch`。两处「设置…」均进入 `settings:sources`，「自定义主题…」进入 `settings:themes`。
4. **控制中心**使用 204px 侧栏，依次提供「服务与 API」「显示与偏好」「外观与材质」。入口通过 `?view=settings&tab=sources|display|themes` 指定页面，窗口复用时通过 `settings-tab` 切换同名页面。侧栏显示已启用数量、服务总数和系统时区。
5. **其他桌面细节**：
   - **全局快捷键** `Alt + Shift + Q` 随时呼出/收起；
   - **全屏自动避让**：定时检测 `SHQueryUserNotificationState`，全屏游戏/视频期间自动隐身；
   - **时区自动双语**：调用 Win32 `GetDynamicTimeZoneInformation`，中国大陆及港澳台时区默认简体中文，新加坡等非中文 UTC+8 及其他时区默认 English，切换语言实时热更新界面与托盘菜单。

### 5.3 服务目录与配置草稿

`explicitSources = true` 标识用户明确选择的服务清单。默认 `enabled = []`。快捷菜单的开关即时生效，控制中心的草稿在点击「保存并刷新」后生效。关闭服务停止展示和轮询，保留凭据。再次开启时按 `providerOrder` 恢复顺序。读取缺少标识的配置时，仅保留已启用且在 QuotaRim 中指定了路径、环境变量来源或保存了密钥的服务。仅使用本机默认登录路径的订阅由用户主动开启。

[服务目录](../src/common/provider_catalog.ts)声明服务标识、名称、徽标、强调色、认证方式、凭据字段和计费方式。`apiCredit` 项通过 `defaultEnvVar` 声明可编辑的默认变量名，DeepSeek 使用 `DEEPSEEK_API_KEY`，OpenAI 使用 `OPENAI_ADMIN_KEY`。新增 API 时，在目录中声明元数据，在后端注册 `QuotaProvider` 和凭据管理器条目，通过 `Config::api_auth_for` 读取通用凭据偏好。

[服务与 API](../src/ui/views/SourcesHub.svelte)采用主从布局（Master–Detail）。左侧 248px 列表按全称、简称或标识搜索，可按订阅和 API 筛选。每行高 50px，显示状态、读数和启用开关。右侧只挂载当前选中项的详情。列表和详情各自滚动，搜索栏、网络入口和保存栏保持可见，服务达到 30 项以上时仍沿用相同布局。

| 认证方式 | 详情与操作 |
| --- | --- |
| `app-server` | GPT / Codex 根据 `codexAccount` 选择本机（`local`）或独立配置（`separate`）。独立账号的 `CODEX_HOME` 为 `%APPDATA%\QuotaRim\codex`。指定 `codexPath` 时使用该文件，本机缺少可执行程序时尝试默认文件 |
| `cli-cmd` | Antigravity 使用本机官方 CLI 的登录状态，可在高级设置指定完整路径并测试额度读取 |
| `api-key` | DeepSeek 显示脱敏密钥和钱包币种，配置预警与严重阈值 |
| `admin-key` | OpenAI 使用组织管理员密钥读取账单，可设置以美元计价的 UTC 自然月预算 |

全局网络代理固定在列表底部。摘要只显示主机和端口，清空并保存后使用系统代理。网络入口独立于服务计数和筛选。

`SettingsWindow` 持有窗口级草稿。`mergeDraft` 逐项合并嵌套偏好，接收托盘、悬浮窗和拖拽更新并保留本地编辑。「保存并刷新」校验所有页的配置，保存材质修改，再用 `save_config` 提交偏好、启动选项和凭据变更。保存期间表单处于 `inert` 状态。凭据管理器模式下，密钥字段传入 `null` 保留原值，空串移除密钥，新值写入凭据管理器。环境变量模式下该字段只能为 `null`。保存成功清空密钥草稿，失败时显示警告并保留输入。

---

## 六、功能清单与交互细节


### 6.1 功能模块总览

| 功能域 | 已支持能力 | 关键实现与配置项 |
| :--- | :--- | :--- |
| **订阅套餐监控** | GPT / Codex 与 Antigravity 按各自的时间窗口展示剩余比例，Antigravity 按模型组展开配额和重置时间 | `src/core/src/providers/{accounts,codex,cli}.rs`、`SubscriptionCard.svelte`、`computePace()` |
| **API 额度监控** | DeepSeek API（CNY/USD 精确总余额、充值/赠送拆分、自定义预警与严重阈值）；OpenAI API（Admin Key 当月 UTC 消费、今日增量、可选月预算上限与进度水位）；支持后续按 `QuotaProvider` Trait 扩展更多平台 | `src/core/src/providers/billing.rs`、`ApiCard.svelte` |
| **双密度视图** | **默认极简模式**（`268px` 单行轻量清单，展示名称、细进度条和订阅剩余比例或 API 金额，窗口高度随启用数动态缩放）；一键切换**全量模式**（`348px` 双轨明细与预算拆解） | `displayMode = "minimal"`（默认）、`HudDrawer.svelte`、顶栏/右键/设置三处同步切换 |
| **多材质主题引擎** | 内置 **5 款纯材质预设**（液态玻璃、雾面瓷霜、工业哑光、瑞士白陶、曜石纯黑）；支持模糊度、透明度、倒角（`4–18px`）、3 种进度条形态（圆润 / 10 格分格块 / 极细线）与强调色实时调节；支持 `QuotaRimTheme` v1 JSON 目录加载（`%APPDATA%\QuotaRim\themes\*.json`）与面板内查看/复制/导入 | `src/core/src/theme.rs`、`ThemeStudio.svelte`、`src/common/theme.ts` |
| **显隐与自由拖拽排序** | 启用开关控制服务显隐，保存后隐藏项跳过后台轮询；**纯指针自由拖拽重排顺序**；内置 **订阅优先 / API 优先 / 名称 A–Z / 按紧缺度自动置顶（Urgency）** 4 种排序预设与 **重置排序** 按钮；排序结果同步作用于边缘状态灯、悬浮窗与托盘摘要 | `SortableSourceList.svelte`、`providerOrder`、`enabled`、`sortMode` |
| **刷新周期与轮询** | 支持 1、3、5、10 分钟预设和自定义周期，订阅与 API 分开设置。悬停时静默刷新超过 60 秒的读数。单源独立指数退避 | `pollSeconds`、`apiPollSeconds`、`src/core/src/scheduler.rs` |
| **时区自动双语** | 启动自动读取 Windows 系统时区（中国大陆/港澳台默认简体中文，新加坡等非中文 UTC+8 及其他时区默认 English）；支持「自动 / 简体中文 / English」实时热切换，同步更新悬浮窗、设置窗、右键菜单、系统托盘与气泡通知 | `src/core/src/locale.rs`、`src/common/i18n.ts`、`menu::sync` |
| **全域右键快捷菜单** | 悬浮窗和边缘条共用一个主题菜单，支持快捷操作、原位管理全部服务与主题、锁定、换边、设置、隐藏及退出 | `ContextMenu.svelte`、`App.svelte`、`desktop::set_context_menu`、`menu::dispatch` |
| **控制中心** | `880×640` 独立窗口。服务目录与单项详情分栏显示，偏好页支持拖拽和刷新设置，材质页提供白底窗口、深色 IDE、彩绘桌面三种预览背景 | `desktop::open_settings`、`SettingsWindow.svelte`、`SourcesHub.svelte`、`ThemeStudio.svelte` |
| **桌面常驻与效率增强** | 默认后台静默运行、不占任务栏、系统托盘动态变色图标与摘要 Tooltip、开机自启、全屏游戏/视频自动隐身、低额度与 5h 重置去重气泡通知、全局快捷键 **`Alt + Shift + Q`**、位置锁定防误拖、一键复制摘要、自定义 HTTP(S) 代理、按 API 选择凭据管理器或系统环境变量 | `desktop.rs`、`windows.rs`、`status.rs`、`vault.rs` |

### 6.2 交互与视觉规范

1. **默认视图与配色**。首次启动采用[默认配置](../configs/default_config.toml)中的极简模式（`displayMode = "minimal"`）。默认主题 [`liquid-glass`](../configs/themes.json) 使用高对比度烟熏玻璃，面板底色为 `#0f1522`，不透明度为 `0.86`。在纯白桌面上，主文字、待配置状态和页脚读数使用 `#f8fafc`，与未悬停面板的对比度约为 11.6:1。镜面高光沿边缘移动。
2. **微型边缘条尽可能小巧且展开即隐藏**：
   - 收起态边缘胶囊压缩至 **`8px × ~49px`**（去掉上下冗余圆点与大留白，每项仅 `3×5px` 状态灯、间距 `3px`，贴屏外侧零多余描边，窗口感应区 `10×60px`）；
   - 展开状态下**自动隐藏**该边缘条，悬浮窗**零缝隙贴紧屏幕左/右边框（`0px`）**展示，不再在面板外侧留出多余突出条。
3. **动效与布局**
   - 驻留期间准备不可交互的面板，按最终尺寸完成内容排版。快速划过、拖拽或打开菜单时释放待展开面板。确认悬停后，面板在 `190ms` 内从 96.5% 等比放大至原尺寸。边栏与面板同步交叉淡化 `125ms`。
   - 动画只改变 `transform` 和 `opacity`。移出时立即开始 `120ms` 收起，完成后卸载面板并恢复原生命中区域。中途重入复用当前面板和动画进度。系统启用减少动效时直接切换。
4. **倒角克制且四角对称圆润**：
   - 面板倒角收敛为 **`10px`**（液态玻璃 / 雾面瓷霜 / 曜石纯黑）与 **`6px`**（工业哑光 / 瑞士白陶），设置页倒角调节范围限制为 **`4–18px`**（避免过大圆角显得臃肿）；
   - 悬浮窗**四个角全部保持一致倒角**并绘制完整四边细边框。
5. **纯材质主题**。主题由配色、阴影、透明度、模糊度、倒角和进度条形态组成。
6. **光标形态与拖拽交互纪律**：
   - 光标移入边缘条、顶栏或悬浮窗空白区时**保持系统默认箭头，不变成小手**；仅在左键按下并移动超过 `4px` 进入真实拖拽后切换为抓取手型（`grabbing`）；
   - 拖拽统一由前端 `setPointerCapture` 触发 Rust Win32 原生最高 125Hz 位置追踪循环，确保在 `WS_EX_NOACTIVATE` 无焦点窗口下也稳定跟随光标实时移动并跨屏左右磁吸。
7. **排序**。数据源支持按住任意行直接上下拖拽重排，并提供预设排序与重置排序入口。

---

## 七、视觉规范与扩展主题引擎（详见配套文档）

UI 视觉、5 款纯材质预设、四角倒角参数与 `QuotaRimTheme` v1 JSON 契约已独立成文并同步更新：
- 视觉与主题规范：[theme_and_ui_v2_spec.md](theme_and_ui_v2_spec.md)
- 可交互前端原型（兼开发调试窗口）：[ui_design_v2.html](ui_design_v2.html)

---

## 八、代码职责与验收

```text
quota-rim/
├── configs/default_config.toml   默认偏好
├── configs/themes.json           五套内置主题
├── src/common/                   前端共享类型与主题转换
├── src/ui/                       界面与样式
├── src/core/                     核心引擎
├── src-tauri/                    Windows 桌面宿主
└── tests/                        前端单测、桌面用例与固定测试数据
```

| 目录 | 模块 | 职责 |
| --- | --- | --- |
| `src/common`、`src/ui` | `types.ts`、`quota_store.svelte.ts`、视图和组件 | 服务目录、前端契约、事件、展示、交互和设置草稿 |
| `src/core/src` | `model.rs`、`constants.rs`、`locale.rs` | 快照、用量窗口、阈值、时区和语言 |
| `src/core/src` | `config.rs`、`files.rs`、`vault.rs`、`theme.rs` | 偏好、文件读写、凭据与主题 |
| `src/core/src` | `scheduler.rs`、`providers.rs` 及 `providers/` | 调度、订阅、API 账单、协议解析与进程限制 |
| `src-tauri/src` | `lib.rs`、`backend.rs`、`ipc.rs`、`connection.rs`、`polling.rs`、`services.rs` | 生命周期、共享状态、命令、刷新计划、快照发布和系统服务接入 |
| `src-tauri/src` | `desktop.rs`、`window_dock.rs`、`windows.rs` | 窗口生命周期、几何、全屏、内存策略和原生操作 |
| `src-tauri/src` | `menu.rs`、`status.rs` | 菜单、托盘图标、摘要和通知 |
| `src-tauri/tests` | `desktop/host.rs`、`native/services.rs` | 仅编入 Rust 测试的桌面入口和隔离服务 |
| `tests` | `desktop.cjs`、`background-desktop.ps1`、`desktop/` | 独立桌面、WebView2 驱动、本地 HTTP 服务、场景断言和报告 |

从仓库根目录执行 `./scripts/check.ps1 -E2E`，进行静态审计、类型检查、Vitest、前端构建、Rust 格式检查、Clippy、工作区测试、Windows 构建和后台桌面验收。加上 `-Soak` 后，隐藏 WebView2 测试静置 120 秒，每 2 秒检查消息响应，随后检查低内存目标、原生窗口裁剪以及设置窗口的创建与销毁。

[桌面端到端用例](../README.md#后台桌面端到端测试)在独立 Windows 桌面中启动 Tauri 测试宿主。宿主核对线程桌面名称和临时 WebView2 目录，使用正式的前端构建、窗口、IPC、调度器和服务适配器。每次启动通过独立配置目录中的 `DevToolsActivePort` 连接 WebView2。回环服务提供测试响应并记录请求路径、授权匹配结果和取消事件。Codex 与 Antigravity 使用测试进程，授权和外部链接由本地回调记录，凭据库、环境变量读取和开机自启使用测试实现。各用例在 `output/e2e/` 下独立记录结果。
