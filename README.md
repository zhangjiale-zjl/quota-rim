<p align="center">
  <img src="src-tauri/icons/128x128.png" width="76" height="76" alt="QuotaRim">
</p>

<p align="center"><strong>QuotaRim</strong></p>

---

<p align="center">
  <a href="https://github.com/zhangjiale-zjl/quota-rim/releases/latest"><img src="docs/assets/badges/download.svg" alt="下载 Windows x64"></a>
  <a href="#快速开始"><img src="docs/assets/badges/start.svg" alt="快速开始"></a>
  <a href="#支持的服务"><img src="docs/assets/badges/services.svg" alt="支持的服务"></a>
  <a href="#日常使用"><img src="docs/assets/badges/panel.svg" alt="日常使用"></a>
  <a href="docs/usage.md"><img src="docs/assets/badges/usage.svg" alt="使用指南"></a>
  <a href="LICENSE"><img src="docs/assets/badges/license.svg" alt="MIT 许可"></a>
</p>

## 快速开始

1. 从 [GitHub Releases](https://github.com/zhangjiale-zjl/quota-rim/releases/latest) 下载 Windows 10 / 11 x64 版。运行安装包，或解压 ZIP 后双击 `quota-rim.exe`。
2. 将鼠标移到屏幕右侧的细边栏，点击「添加订阅或 API」。
3. 选择服务，[连接订阅账号](docs/usage.md#连接订阅账号)或[配置 API 密钥](docs/usage.md#配置-api-服务)，点击「保存并刷新」。

QuotaRim 只刷新你启用的服务。右键点击边栏，进入「服务与 API」即可隐藏或恢复某一项。隐藏后停止刷新，保留账号和密钥设置。

## 支持的服务

| 服务 | 面板显示 |
| --- | --- |
| GPT / Codex | 5 小时和每周剩余额度、重置倒计时、套餐和可用积分 |
| Antigravity | 各模型组的剩余额度和重置时间 |
| DeepSeek API | 钱包余额、充值与赠送明细、余额提醒 |
| OpenAI API | 本月和今日消费（UTC），设置月预算后可查看已消费比例 |

## 日常使用

- **展开与收起**　鼠标靠近边栏时展开面板，移开后自动收起。点击图钉保持展开，按 `Alt+Shift+Q` 切换面板。
- **查看额度**　极简模式每行显示一个服务。点击「全量」查看重置时间、模型组和账单明细。
- **读懂进度条**　订阅条越长，剩余额度越多。OpenAI API 预算条越长，本月已花的预算越多。
- **排序与提醒**　在「显示与偏好」中可将额度紧张的服务自动置顶，开启低额度与重置提醒。
- **调整面板**　拖动顶栏可跨屏移动、左右贴边。拖动全量面板的短横条调整高度，双击恢复自动高度。

[面板视图](docs/usage.md#读懂面板) · [五款主题](docs/usage.md#管理边栏和主题) · [隐藏或恢复服务](docs/usage.md#隐藏或恢复服务)

## 许可与反馈

QuotaRim 采用 [MIT 许可证](LICENSE)。开发相关内容见[开发指南](docs/development.md)。在 [Issues](https://github.com/zhangjiale-zjl/quota-rim/issues) 反馈问题时，请附上复现步骤，隐去账号和密钥。
