# QuotaRim 使用指南

[项目首页](../README.md) · [下载最新版](https://github.com/zhangjiale-zjl/quota-rim/releases/latest) · [反馈问题](https://github.com/zhangjiale-zjl/quota-rim/issues)

## 安装和首次运行

QuotaRim 支持 Windows 10 和 Windows 11 x64，需要 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

| 下载文件 | 使用方法 |
| --- | --- |
| `*-windows-x64-setup.exe` | 运行安装程序，安装到当前 Windows 用户 |
| `*-windows-x64.zip` | 解压到固定目录，启动其中的 `quota-rim.exe` |

两种方式共用当前 Windows 用户的配置和凭据。要核对文件，在下载目录打开 PowerShell，运行 `Get-FileHash -Algorithm SHA256 .\QuotaRim-v*-windows-x64*`，与同一版本发布页的 `SHA256SUMS.txt` 比对。

首次启动时，屏幕右侧出现一条细边栏。鼠标靠近后，点击「添加订阅或 API」。也可以右键点击系统托盘图标，选择「设置…」打开控制中心。

## 连接订阅账号

进入「服务与 API」，选择订阅，点击「添加订阅」或打开服务开关。选择登录方式，看到「账号已连接」后点击「保存并刷新」。

### GPT / Codex

安装[官方 Codex CLI](https://learn.chatgpt.com/docs/cli)，选择适合的账号来源。

- **使用本机已有账号** 复用已登录 Codex 的 ChatGPT 账号。
- **使用 ChatGPT 登录** 在系统浏览器完成授权。独立账号由 Codex 管理，登录状态保存在 `%APPDATA%\QuotaRim\codex`。本机 Codex 继续使用原账号。可以点击「登录其他 ChatGPT 账号」切换独立账号。
- **高级设置** 支持指定 Codex 凭据文件的完整路径。手动路径优先于账号选择，重新连接账号成功后，待保存的手动路径会清空。

### Antigravity

安装[官方 Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) 1.5.22 或更新版本。运行 `agy --version` 可检查版本，Windows 默认安装目录为 `%LOCALAPPDATA%\agy\bin`。

选择「使用本机已有账号」或「使用 Google 登录」。QuotaRim 与 Antigravity CLI 共用账号。切换账号前，请先在官方客户端退出。若找不到命令，可在「高级设置」指定 `agy.exe` 的完整路径并测试连接。

两种订阅的登录等待时间上限均为 3 分钟。点击「取消连接」、切换服务或离开服务页会结束等待。

## 配置 API 服务

在「服务与 API」中选中服务，填写凭据和需要的提醒选项，点击「保存并刷新」。

- **DeepSeek API** 使用普通 API Key。面板按账户币种显示可用余额，并区分充值余额与赠送余额。可分别设置预警和严重阈值，严重阈值应小于或等于预警值。
- **OpenAI API** 使用可读取组织账单的 Admin API Key。面板按 UTC 自然月统计本月累计消费和今日消费。填入月预算后，会显示消费进度和预算余量。预算由你自行设定，余量代表本月预算中尚未使用的金额。

### 保存或移除密钥

在「控制中心 → 服务与 API」中选择 DeepSeek 或 OpenAI。每个服务独立选择凭据来源，默认使用 **凭据管理器**。密钥保存在 Windows 凭据管理器中，服务名为 `QuotaRim`。要删除已保存的密钥，点击移除按钮并保存。

使用 **系统环境变量** 时，按以下步骤配置。

1. 在 Windows「系统属性 → 高级 → 环境变量」中创建用户变量或系统变量，在 Windows 中填写密钥值。
2. 在 QuotaRim 中选择「系统环境变量」，只填写变量名。DeepSeek 默认使用 `DEEPSEEK_API_KEY`，OpenAI 默认使用 `OPENAI_ADMIN_KEY`。可以改用自定义名称，长度为 1–128 个字符，只允许英文字母、数字和下划线，首字符不能是数字。
3. 点击「保存并刷新」。已检测到的变量显示脱敏后缀。若提示「未检测到变量」，请核对变量名和值后刷新。检测到变量仅表示存在非空值，密钥权限以服务返回的结果为准。

QuotaRim 依次读取当前进程、Windows 当前用户和系统环境中的非空值。进程中没有同名值时，新建的 Windows 变量无需重启即可检测。若进程已继承同名旧值，更新后需要重新启动 QuotaRim 并确保启动环境已更新。

非敏感偏好保存在 `%APPDATA%\QuotaRim\config.toml`（见[默认配置](../configs/default_config.toml)）。环境变量模式只保存来源和变量名，QuotaRim 不保存变量值，也不会回退到凭据管理器。切换来源会保留已加密保存的密钥，可在凭据管理器模式下单独移除。

## 读懂面板

点击顶栏的「全量」或「极简」切换视图。极简模式每行显示一个服务。全量模式下，点击 Antigravity 右侧的箭头可以展开模型组。

<details>
<summary>查看极简面板</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="screenshots/compact-dark.png">
    <img src="screenshots/compact.png" width="268" alt="示例数据，极简模式，每个服务用一行展示剩余额度、余额或消费">
  </picture>
</p>

</details>

<details>
<summary>查看全量面板</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="screenshots/overview-dark.png">
    <img src="screenshots/overview.png" width="348" alt="示例数据，全量模式，展开 5 小时和每周额度、重置倒计时、钱包明细与月预算进度">
  </picture>
</p>

</details>

| 读数 | 含义 |
| --- | --- |
| 订阅进度条 | 有色部分表示剩余比例，满额时填满，耗尽或限流时留空。5 小时和每周额度独立计算，只有周额度的账号只显示周窗口 |
| 重置倒计时 | `↻` 后是距离重置的时间。悬停在周额度行可查看该窗口的倒计时 |
| 用量节奏 | 消耗偏快时，面板按当前速度估算何时耗尽。实际时间取决于后续使用量 |
| 钱包与预算 | DeepSeek 显示可用余额。OpenAI 的预算条表示已消费比例，例如月预算为 10 美元、消费 2 美元时填充 20% |

在「显示与偏好」中可以选择「按紧缺度自动置顶」、手动拖动服务排序，或按订阅、API 和名称排列。启用「低额度与重置提醒」后，5 小时窗口余量低于 15% 时会收到提示，发生重置后可收到恢复提示。订阅和 API 的刷新间隔可以分别配置。

## 管理边栏和主题

- **展开与收起** 用鼠标悬停或全局快捷键 `Alt+Shift+Q` 切换面板。点击图钉保持展开。全屏时自动隐藏、快捷键和登录时启动都可以在「显示与偏好」中设置。
- **位置和高度** 拖动边栏或面板顶栏可改变位置，支持跨屏和左右贴边。全量面板自动适应内容，默认最高 580 像素。拖动顶部或底部中央的短横条设置固定高度，松手后记住，双击恢复自动高度。可调范围为 148–960 像素，实际显示受当前屏幕工作区限制。
- **主题** 在「外观与材质」中选择五种预设，调整模糊度、透明度、圆角、强调色和进度条。可[查看分段样式](screenshots/segmented.png)，也可以导入或导出主题 JSON。自定义主题目录为 `%APPDATA%\QuotaRim\themes\`。

![外观与材质设置，左侧为主题与参数，右侧实时预览面板](screenshots/themes.png)

## 隐藏或恢复服务

右键点击边栏或悬浮窗，在「服务与 API」里关闭对应服务，修改立即生效。通过控制中心修改时，点击「保存并刷新」生效。关闭服务会从悬浮窗和托盘摘要中隐藏该项并停止刷新，已保存的路径和凭据可以继续复用。「重置排序」只改变顺序。
