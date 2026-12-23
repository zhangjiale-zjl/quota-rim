import { DAY, FIVE_HOURS, NAMES, WEEK } from './constants'
import type { HealthStatus, Locale } from './types'

export interface Messages {
  onlineBadge: string
  refreshNow: string
  pinPanel: string
  openSettings: string
  contextMenu: string
  closeMenu: string
  menuBack: string
  menuSettings: string
  copyQuota: string
  manageServices: string
  customizeThemes: string
  lockPosition: string
  snapLeft: string
  snapRight: string
  hideToTray: string
  quitApp: string
  toFull: string
  toMinimal: string
  dragHint: string
  heightHint: string
  railAria: string
  subscriptionsSection: string
  apiSection: string
  windowsCaption: string
  configureKeys: string
  emptyEnabled: string
  addServices: string
  remainingShort: string
  limitReached: string
  creditsLabel: string
  walletAvailable: string
  walletUnavailable: string
  budgetLabel: string
  todayLabel: string
  budgetRemainingLabel: string
  monthUtcSpend: string
  waitingSync: string
  updatedAgoSuffix: string
  refreshEveryPrefix: string
  refreshEverySuffix: string
  dockLeft: string
  dockRight: string
  sideLeftShort: string
  sideRightShort: string
  addSubscription: string
  accountTitle: string
  localAccount: string
  codexLogin: string
  googleLogin: string
  separateAccount: string
  switchAccount: string
  disconnect: string
  accountLocalHint: string
  accountAgyHint: string
  manualAccount: string
  connectionPending: string
  pendingSave: string
  codexPathNote: string
  waitingLogin: string
  cancelConnection: string
  connectionReady: string
  advancedSettings: string
  installGuide: string
  settingsTitle: string
  backToHud: string
  tabThemes: string
  tabDisplay: string
  tabSources: string
  saveAndRefresh: string
  saving: string
  savedToast: string
  sourcesSubtitle: string
  displaySubtitle: string
  themesSubtitle: string
  unsaved: string
  dismiss: string
  searchProviders: string
  allProviders: string
  noResults: string
  clearSearch: string
  network: string
  globalProxy: string
  systemDefault: string
  clearProxy: string
  proxyHint: string
  invalidProxy: string
  invalidProxyLabel: string
  localKind: string
  apiKind: string
  usageBalance: string
  hiddenHint: string
  pathLabel: string
  commandLabel: string
  defaultHint: string
  commandNote: string
  credentialSource: string
  sourceVault: string
  sourceEnv: string
  envVarLabel: string
  envDetected: string
  envPending: string
  envMissing: string
  envHint: string
  invalidEnvVar: string
  checkCredentials: string
  vaultSaved: string
  vaultEmpty: string
  vaultUnknown: string
  cancelRemoval: string
  removalPending: string
  keyHint: string
  enterKey: string
  thresholdTitle: string
  thresholdHint: string
  budgetHint: string
  invalidMoney: string
  invalidInterval: string
  catalogHint: string
  backdropWhite: string
  backdropDark: string
  backdropColor: string
  visibleOrderTitle: string
  dragOrderHint: string
  sortPresetSubs: string
  sortPresetApis: string
  sortPresetAlpha: string
  sortPresetUrgency: string
  sortResetDefault: string
  sortUrgencyBadge: string
  kindSubShort: string
  kindApiShort: string
  refreshSection: string
  subRefreshMin: string
  apiRefreshMin: string
  minutesUnit: string
  languageSection: string
  autoTimezone: string
  langAuto: string
  langZh: string
  langEn: string
  detectedTzLabel: string
  windowSection: string
  dockSideLabel: string
  monitorLabel: string
  primaryMonitor: string
  hideFullscreen: string
  lowQuotaAlerts: string
  launchAtLogin: string
  lockPositionLabel: string
  hotkeyLabel: string
  defaultModeLabel: string
  modeMinimalDesc: string
  modeFullDesc: string
  rightClickTip: string
  livePreviewTitle: string
  paceFastPrefix: string
  paceFastSuffix: string
  paceSteady: string
  pacePlenty: string
  disabledLabel: string
  testAgyBtn: string
  testingAgy: string
  agyOk: string
  apiVaultTitle: string
  deleteKey: string
  dsWarnLabel: string
  dsCritLabel: string
  openaiAdminNote: string
  monthlyBudgetUsd: string
  optionalPlaceholder: string
  proxyLabel: string
  proxyPlaceholder: string
  themePresetsTitle: string
  materialTuneTitle: string
  panelBlurLabel: string
  panelOpacityLabel: string
  radiusLabel: string
  barStyleLabel: string
  barSmooth: string
  barSegmented: string
  barMinimalLine: string
  accentLabel: string
  saveCustomTheme: string
  customThemeSaved: string
  devJsonToggle: string
  copyJson: string
  copiedJson: string
  importJson: string
  importPlaceholder: string
  importSuccess: string
  importError: string
  themeDirHint: string
  window5h: string
  window7d: string
  windowDay: string
  toppedUp: string
  granted: string
  desktopDisconnected: string
  statusLabels: Record<HealthStatus, string>
  errorHints: Record<string, string>
}

export const MESSAGES: Record<Locale, Messages> = {
  'zh-CN': {
    onlineBadge: '在线',
    refreshNow: '立即刷新',
    pinPanel: '钉选面板',
    openSettings: '控制中心',
    contextMenu: 'QuotaRim 快捷菜单',
    closeMenu: '关闭菜单',
    menuBack: '返回',
    menuSettings: '设置…',
    copyQuota: '复制额度摘要',
    manageServices: '管理服务与密钥…',
    customizeThemes: '自定义主题…',
    lockPosition: '锁定位置',
    snapLeft: '移动到左边缘',
    snapRight: '移动到右边缘',
    hideToTray: '隐藏至托盘',
    quitApp: '退出 QuotaRim',
    toFull: '全量',
    toMinimal: '极简',
    dragHint: '按住顶栏可上下拖动，横拖至对侧边缘自动磁吸',
    heightHint: '上下拖动调整面板高度，双击恢复自动高度',
    railAria: '展开 QuotaRim，按住可上下拖动或跨边磁吸',
    subscriptionsSection: '订阅额度',
    apiSection: 'API 额度',
    windowsCaption: '5h / 7d',
    configureKeys: '+ 配置 API',
    emptyEnabled: '还没有启用的服务',
    addServices: '添加订阅或 API',
    remainingShort: '剩余',
    limitReached: '已限流',
    creditsLabel: '可用积分',
    walletAvailable: '余额充足',
    walletUnavailable: '不可用',
    budgetLabel: '预算',
    todayLabel: '今日',
    budgetRemainingLabel: '余',
    monthUtcSpend: '本月消费 · UTC',
    waitingSync: '等待同步',
    updatedAgoSuffix: 's 前',
    refreshEveryPrefix: '每 ',
    refreshEverySuffix: ' 刷新',
    dockLeft: '左边缘',
    dockRight: '右边缘',
    sideLeftShort: '左侧',
    sideRightShort: '右侧',
    addSubscription: '添加订阅',
    accountTitle: '订阅账号',
    localAccount: '使用本机已有账号',
    codexLogin: '使用 ChatGPT 登录',
    googleLogin: '使用 Google 登录',
    separateAccount: 'QuotaRim 独立账号',
    switchAccount: '登录其他 ChatGPT 账号',
    disconnect: '断开连接',
    accountLocalHint: '可复用本机 Codex 登录。浏览器登录的账号单独保存，不会替换本机 Codex 账号。',
    accountAgyHint: '与 Antigravity CLI 共用账号。切换账号前，请先在官方客户端退出。',
    manualAccount: '自定义凭据文件',
    connectionPending: '保存后开始同步额度',
    pendingSave: '待保存',
    codexPathNote: '填写完整路径后将优先使用该文件。留空使用上方选择的账号。',
    waitingLogin: '请在浏览器中完成登录…',
    cancelConnection: '取消连接',
    connectionReady: '账号已连接',
    advancedSettings: '高级设置',
    installGuide: '查看官方安装说明',
    settingsTitle: '控制中心',
    backToHud: '返回',
    tabThemes: '外观与材质',
    tabDisplay: '显示与偏好',
    tabSources: '服务与 API',
    saveAndRefresh: '保存并刷新',
    saving: '正在保存…',
    savedToast: '已保存',
    sourcesSubtitle: '开启服务并保存即可展示。关闭后停止刷新，保留凭据。',
    displaySubtitle: '选择悬浮窗显示的内容，设置刷新频率和窗口行为。',
    themesSubtitle: '调整悬浮窗材质，在不同桌面背景下预览效果。',
    unsaved: '有未保存更改',
    dismiss: '关闭提示',
    searchProviders: '搜索服务或 API',
    allProviders: '全部',
    noResults: '没有匹配的服务',
    clearSearch: '清除搜索',
    network: '网络',
    globalProxy: '全局网络代理',
    systemDefault: '系统默认',
    clearProxy: '清空',
    proxyHint: '所有 HTTP(S) 请求共用此代理。留空时跟随系统代理设置。',
    invalidProxy: '请输入 HTTP(S) 地址，仅包含主机名和可选端口。',
    invalidProxyLabel: '地址无效',
    localKind: '本地订阅',
    apiKind: 'API 额度',
    usageBalance: '可用余额',
    hiddenHint: '开启并保存后，悬浮窗将显示该服务并定时刷新。',
    pathLabel: 'OAuth 凭据文件',
    commandLabel: 'CLI 可执行文件',
    defaultHint: '默认路径',
    commandNote: '留空时在系统 PATH 中查找命令，或指定完整路径。',
    credentialSource: '凭据来源',
    sourceVault: '凭据管理器',
    sourceEnv: '系统环境变量',
    envVarLabel: '环境变量名',
    envDetected: '已检测到',
    envPending: '保存后检测',
    envMissing: '未检测到变量',
    envHint: '只填写环境变量名，具体密钥内容请在 Windows 系统环境变量中自行配置。',
    invalidEnvVar: '变量名限 1 到 128 个英文字母、数字或下划线，不能以数字开头。请勿填写密钥明文。',
    checkCredentials: '请配置下方选中的凭据来源，然后保存并刷新。',
    vaultSaved: '已加密保存',
    vaultEmpty: '未配置',
    vaultUnknown: '状态未知',
    cancelRemoval: '取消移除',
    removalPending: '保存后移除',
    keyHint: '留空保留已保存的密钥。',
    enterKey: '请在下方填写或更新有效的 API 密钥。',
    thresholdTitle: '余额提醒',
    thresholdHint: '余额达到或低于阈值时提醒。严重阈值不能高于预警值。',
    budgetHint: '按 UTC 自然月统计。留空只显示消费金额，不计算预算进度。',
    invalidMoney: '请检查金额及预警阈值，金额最多保留两位小数。',
    invalidInterval: '刷新间隔须为 1 到 1440 的整数分钟。',
    catalogHint: '更多服务可通过 QuotaProvider 注册表和服务目录接入。',
    backdropWhite: '白底窗口',
    backdropDark: '深色 IDE',
    backdropColor: '彩绘桌面',
    visibleOrderTitle: '显示与排序',
    dragOrderHint: '拖动服务行调整悬浮窗和边缘条的顺序。',
    sortPresetSubs: '订阅优先',
    sortPresetApis: 'API 优先',
    sortPresetAlpha: '名称 A–Z',
    sortPresetUrgency: '按紧缺度自动置顶',
    sortResetDefault: '重置排序',
    sortUrgencyBadge: '按紧缺度自动置顶，拖动可切回手动排序。',
    kindSubShort: '订阅',
    kindApiShort: 'API',
    refreshSection: '刷新间隔',
    subRefreshMin: '订阅',
    apiRefreshMin: 'API',
    minutesUnit: '分钟',
    languageSection: '界面语言',
    autoTimezone: '自动模式根据系统时区选择语言。',
    langAuto: '自动',
    langZh: '简体中文',
    langEn: 'English',
    detectedTzLabel: '当前时区',
    windowSection: '窗口与系统',
    dockSideLabel: '停靠边',
    monitorLabel: '显示器',
    primaryMonitor: '主显示器',
    hideFullscreen: '全屏时自动隐藏',
    lowQuotaAlerts: '低额度与重置提醒',
    launchAtLogin: '登录时启动',
    lockPositionLabel: '锁定悬浮窗位置',
    hotkeyLabel: '全局快捷键',
    defaultModeLabel: '默认视图',
    modeMinimalDesc: '极简模式',
    modeFullDesc: '全量模式',
    rightClickTip: '右键点击悬浮窗或边缘条，可启停服务、切换主题或打开设置。',
    livePreviewTitle: '实时预览',
    paceFastPrefix: '⚡ 约 ',
    paceFastSuffix: ' 耗尽',
    paceSteady: '节奏均衡',
    pacePlenty: '余量充裕',
    disabledLabel: '已隐藏',
    testAgyBtn: `测试 ${NAMES.agy} CLI`,
    testingAgy: '正在检测…',
    agyOk: '连接成功',
    apiVaultTitle: 'Windows 凭据管理器',
    deleteKey: '移除密钥',
    dsWarnLabel: '余额预警',
    dsCritLabel: '严重阈值',
    openaiAdminNote: '使用具有只读账单和用量权限的组织管理员密钥。',
    monthlyBudgetUsd: '月预算',
    optionalPlaceholder: '可选',
    proxyLabel: 'HTTP(S) 代理地址',
    proxyPlaceholder: '例如 http://127.0.0.1:7897',
    themePresetsTitle: '主题预设',
    materialTuneTitle: '材质调节',
    panelBlurLabel: '模糊',
    panelOpacityLabel: '不透明度',
    radiusLabel: '圆角',
    barStyleLabel: '进度条',
    barSmooth: '圆润',
    barSegmented: '分段',
    barMinimalLine: '细线',
    accentLabel: '强调色',
    saveCustomTheme: '保存自定义主题',
    customThemeSaved: '主题已保存到配置目录',
    devJsonToggle: '主题 JSON',
    copyJson: '复制 JSON',
    copiedJson: '已复制 ✓',
    importJson: '导入 JSON 主题',
    importPlaceholder: '粘贴符合 QuotaRimTheme v1 契约的 JSON…',
    importSuccess: '已导入并切换主题',
    importError: 'JSON 格式或参数无效',
    themeDirHint: '扩展主题目录：%APPDATA%\\QuotaRim\\themes\\*.json',
    window5h: '5h',
    window7d: '7d',
    windowDay: '日用',
    toppedUp: '充值',
    granted: '赠送',
    desktopDisconnected: '桌面服务未连接',
    statusLabels: {
      healthy: '正常',
      caution: '偏低',
      critical: '告急',
      authRequired: '待配置',
      error: '异常',
      pending: '同步中',
    },
    errorHints: {
      gpt_auth: '未检测到有效的 ChatGPT 登录，请在服务设置中连接账号。',
      codex_missing: '未找到 Codex。请安装官方 Codex CLI 后重试，或在高级设置指定凭据文件。',
      codex_start: '无法连接 Codex 账号服务，请检查客户端版本和运行权限。',
      login_failed: '登录未完成，请重试。',
      login_browser: '无法打开官方登录页，请检查默认浏览器。',
      connection_cancelled: '已取消连接',
      connection_busy: '已有账号正在连接，请先完成或取消。',
      connection_timeout: '连接超时，请重试。',
      agy_missing: `未找到 ${NAMES.agy} CLI。请安装 1.5.22 或更新版本，或在高级设置中指定路径。`,
      agy_auth: '请通过 Google 登录，并确认 Antigravity CLI 支持额度查询。',
      agy_job: `无法为 ${NAMES.agy} CLI 设置进程限制，请检查运行权限`,
      deepseek_auth: '请检查 DeepSeek API 密钥是否有效',
      openai_auth: '请检查 OpenAI 组织管理员密钥及账单读取权限',
      deepseek_env_missing: '请在 Windows 环境变量中设置 DeepSeek API 密钥，核对变量名后刷新。',
      openai_env_missing: '请在 Windows 环境变量中设置 OpenAI 组织管理员密钥，核对变量名后刷新。',
      rate_limited: '请求过于频繁，已自动放缓重试',
      timeout: '请求超时，请检查网络或代理',
      network_error: '网络连接失败，请检查网络或代理设置',
      invalid_response: '响应格式异常，请稍后刷新',
      service_unavailable: '上游服务暂不可用，请稍后重试',
    },
  },
  'en-US': {
    onlineBadge: 'live',
    refreshNow: 'Refresh now',
    pinPanel: 'Pin panel',
    openSettings: 'Control Center',
    contextMenu: 'QuotaRim quick menu',
    closeMenu: 'Close menu',
    menuBack: 'Back',
    menuSettings: 'Settings…',
    copyQuota: 'Copy Quota Summary',
    manageServices: 'Manage Services & Keys…',
    customizeThemes: 'Customize Themes…',
    lockPosition: 'Lock Position',
    snapLeft: 'Snap to Left Edge',
    snapRight: 'Snap to Right Edge',
    hideToTray: 'Hide to Tray',
    quitApp: 'Quit QuotaRim',
    toFull: 'Full',
    toMinimal: 'Mini',
    dragHint: 'Drag header up/down or across screen to snap left/right',
    heightHint: 'Drag to resize the panel. Double-click for automatic height.',
    railAria: 'Expand QuotaRim, drag vertically or across sides to snap',
    subscriptionsSection: 'SUBSCRIPTIONS',
    apiSection: 'API CREDITS',
    windowsCaption: '5h / 7d',
    configureKeys: '+ Set up APIs',
    emptyEnabled: 'No services enabled',
    addServices: 'Add subscription or API',
    remainingShort: 'Left',
    limitReached: 'Limit',
    creditsLabel: 'Credits',
    walletAvailable: 'Active',
    walletUnavailable: 'Inactive',
    budgetLabel: 'Budget',
    todayLabel: 'Today',
    budgetRemainingLabel: 'Left',
    monthUtcSpend: 'MTD spend · UTC',
    waitingSync: 'Waiting',
    updatedAgoSuffix: 's ago',
    refreshEveryPrefix: 'Every ',
    refreshEverySuffix: '',
    dockLeft: 'Left edge',
    dockRight: 'Right edge',
    sideLeftShort: 'Left',
    sideRightShort: 'Right',
    addSubscription: 'Add subscription',
    accountTitle: 'Subscription account',
    localAccount: 'Use local account',
    codexLogin: 'Continue with ChatGPT',
    googleLogin: 'Sign in with Google',
    separateAccount: 'Separate QuotaRim account',
    switchAccount: 'Switch ChatGPT account',
    disconnect: 'Disconnect',
    accountLocalHint: 'Use your existing Codex session or sign in separately for QuotaRim. Your local Codex account stays signed in.',
    accountAgyHint: 'Shares the Antigravity CLI account. Sign out in the official client before switching accounts.',
    manualAccount: 'Custom credentials file',
    connectionPending: 'Save to start syncing quota',
    pendingSave: 'Save pending',
    codexPathNote: 'An absolute file path overrides the account above. Leave blank to use the selected account.',
    waitingLogin: 'Complete sign-in in your browser…',
    cancelConnection: 'Cancel connection',
    connectionReady: 'Account connected',
    advancedSettings: 'Advanced settings',
    installGuide: 'Official installation guide',
    settingsTitle: 'Control Center',
    backToHud: 'Done',
    tabThemes: 'Appearance',
    tabDisplay: 'Display & preferences',
    tabSources: 'Services & APIs',
    saveAndRefresh: 'Save & refresh',
    saving: 'Saving…',
    savedToast: 'Saved',
    sourcesSubtitle: 'Enable a service and save to show it. Turning it off stops polling and keeps credentials.',
    displaySubtitle: 'Choose what appears in the panel, how often it updates and how it behaves.',
    themesSubtitle: 'Tune the panel material and preview it against different desktops.',
    unsaved: 'Unsaved changes',
    dismiss: 'Dismiss',
    searchProviders: 'Search services or APIs',
    allProviders: 'All',
    noResults: 'No matching services',
    clearSearch: 'Clear search',
    network: 'Network',
    globalProxy: 'Global proxy',
    systemDefault: 'System default',
    clearProxy: 'Clear',
    proxyHint: 'All HTTP(S) requests use this proxy. Leave blank to use the system proxy.',
    invalidProxy: 'Use an HTTP(S) URL with only a host and optional port.',
    invalidProxyLabel: 'Invalid address',
    localKind: 'Local subscription',
    apiKind: 'API credits',
    usageBalance: 'Available balance',
    hiddenHint: 'Enable and save to show this service and refresh it automatically.',
    pathLabel: 'OAuth credentials file',
    commandLabel: 'CLI executable',
    defaultHint: 'Default path',
    commandNote: 'Leave blank to search PATH or enter the full executable path.',
    credentialSource: 'Credential source',
    sourceVault: 'Credential Vault',
    sourceEnv: 'Env Variable',
    envVarLabel: 'Environment variable name',
    envDetected: 'Detected',
    envPending: 'Check after saving',
    envMissing: 'Variable not found',
    envHint: 'Enter only the variable name. Set the key in Windows Environment Variables.',
    invalidEnvVar: 'Use 1–128 English letters, digits or underscores. Start with a letter or underscore. Never enter the key here.',
    checkCredentials: 'Set up the selected credential source, then save and refresh.',
    vaultSaved: 'Encrypted',
    vaultEmpty: 'Not configured',
    vaultUnknown: 'Unavailable',
    cancelRemoval: 'Keep key',
    removalPending: 'Removal pending',
    keyHint: 'Leave blank to keep the saved key.',
    enterKey: 'Enter or update your API key below.',
    thresholdTitle: 'Balance alerts',
    thresholdHint: 'The critical amount cannot exceed the low balance threshold.',
    budgetHint: 'Spend is tracked by UTC month. Leave blank to show spend without a budget.',
    invalidMoney: 'Check amounts and alert thresholds. Use up to two decimal places.',
    invalidInterval: 'Use whole minutes from 1 to 1440 for refresh intervals.',
    catalogHint: 'Extend the QuotaProvider registry and provider catalog.',
    backdropWhite: 'White window',
    backdropDark: 'Dark IDE',
    backdropColor: 'Colorful desktop',
    visibleOrderTitle: 'Visibility & order',
    dragOrderHint: 'Drag rows to reorder the panel and edge rail.',
    sortPresetSubs: 'Subs first',
    sortPresetApis: 'APIs first',
    sortPresetAlpha: 'Name A–Z',
    sortPresetUrgency: 'Urgent first (auto)',
    sortResetDefault: 'Reset order',
    sortUrgencyBadge: 'Urgent items appear first. Drag to switch to manual order.',
    kindSubShort: 'Sub',
    kindApiShort: 'API',
    refreshSection: 'Refresh interval',
    subRefreshMin: 'Subscriptions',
    apiRefreshMin: 'APIs',
    minutesUnit: 'min',
    languageSection: 'Language',
    autoTimezone: 'Auto uses the system time zone.',
    langAuto: 'Auto',
    langZh: '简体中文',
    langEn: 'English',
    detectedTzLabel: 'Timezone',
    windowSection: 'Window & system',
    dockSideLabel: 'Dock side',
    monitorLabel: 'Monitor',
    primaryMonitor: 'Primary',
    hideFullscreen: 'Hide in fullscreen',
    lowQuotaAlerts: 'Low quota & reset alerts',
    launchAtLogin: 'Launch at login',
    lockPositionLabel: 'Lock panel position',
    hotkeyLabel: 'Global shortcut',
    defaultModeLabel: 'Default view',
    modeMinimalDesc: 'Minimal',
    modeFullDesc: 'Full',
    rightClickTip: 'Right-click the panel or edge rail to toggle services, switch themes or open settings.',
    livePreviewTitle: 'Live preview',
    paceFastPrefix: '⚡ ~',
    paceFastSuffix: ' left',
    paceSteady: 'On pace',
    pacePlenty: 'Plenty',
    disabledLabel: 'Hidden',
    testAgyBtn: `Test ${NAMES.agy} CLI`,
    testingAgy: 'Testing…',
    agyOk: 'Connected',
    apiVaultTitle: 'Windows Credential Manager',
    deleteKey: 'Remove key',
    dsWarnLabel: 'Low balance',
    dsCritLabel: 'Critical balance',
    openaiAdminNote: 'Use an organization Admin Key with read-only billing and usage access.',
    monthlyBudgetUsd: 'Monthly budget',
    optionalPlaceholder: 'Optional',
    proxyLabel: 'HTTP(S) proxy URL',
    proxyPlaceholder: 'e.g. http://127.0.0.1:7897',
    themePresetsTitle: 'Theme presets',
    materialTuneTitle: 'Material controls',
    panelBlurLabel: 'Blur',
    panelOpacityLabel: 'Opacity',
    radiusLabel: 'Radius',
    barStyleLabel: 'Bar style',
    barSmooth: 'Smooth',
    barSegmented: 'Segmented',
    barMinimalLine: 'Hairline',
    accentLabel: 'Accent',
    saveCustomTheme: 'Save custom theme',
    customThemeSaved: 'Theme saved to config folder',
    devJsonToggle: 'Theme JSON',
    copyJson: 'Copy JSON',
    copiedJson: 'Copied ✓',
    importJson: 'Import Theme JSON',
    importPlaceholder: 'Paste a QuotaRimTheme v1 JSON manifest…',
    importSuccess: 'Theme imported and applied',
    importError: 'Invalid theme JSON or values',
    themeDirHint: 'Drop custom themes in %APPDATA%\\QuotaRim\\themes\\*.json',
    window5h: '5h',
    window7d: '7d',
    windowDay: 'Day',
    toppedUp: 'Topped up',
    granted: 'Granted',
    desktopDisconnected: 'Desktop service unavailable',
    statusLabels: {
      healthy: 'OK',
      caution: 'Low',
      critical: 'Crit',
      authRequired: 'Setup',
      error: 'Error',
      pending: 'Sync',
    },
    errorHints: {
      gpt_auth: 'Connect your ChatGPT account in Services.',
      codex_missing: 'Install the official Codex CLI or choose a credentials file in Advanced settings.',
      codex_start: 'Cannot connect to Codex. Check its version and permissions.',
      login_failed: 'Sign-in did not finish. Please retry.',
      login_browser: 'Could not open sign-in. Check your default browser.',
      connection_cancelled: 'Connection cancelled',
      connection_busy: 'Finish or cancel the current connection first.',
      connection_timeout: 'Connection timed out. Please retry.',
      agy_missing: `${NAMES.agy} CLI not found. Install v1.5.22 or newer, or choose a path in Advanced settings.`,
      agy_auth: 'Sign in with Google and check that your Antigravity CLI supports quota reporting.',
      agy_job: `Unable to set process limits for the ${NAMES.agy} CLI. Check permissions.`,
      deepseek_auth: 'Check that your DeepSeek API key is valid',
      openai_auth: 'Check your OpenAI organization Admin Key and billing access',
      deepseek_env_missing: 'Set the DeepSeek API key in Windows Environment Variables, check the name and refresh.',
      openai_env_missing: 'Set the OpenAI organization Admin Key in Windows Environment Variables, check the name and refresh.',
      rate_limited: 'Rate limited — backoff active',
      timeout: 'Request timed out — check network or proxy',
      network_error: 'Connection failed — check network or proxy',
      invalid_response: 'Unexpected response format — refresh later',
      service_unavailable: 'Service temporarily unavailable',
    },
  },
}

export function msg(locale: Locale): Messages {
  return MESSAGES[locale]
}

export function windowLabel(locale: Locale, seconds: number): string {
  const m = MESSAGES[locale]
  if (seconds === WEEK) return m.window7d
  if (seconds === DAY) return m.windowDay
  if (seconds === FIVE_HOURS) return m.window5h
  return m.window5h
}

export function errorText(locale: Locale, code: string | null, fallback: string | null): string {
  const m = MESSAGES[locale]
  if (code && code in m.errorHints) return m.errorHints[code]
  return fallback ?? m.statusLabels.error
}

export function breakdownLabel(locale: Locale, raw: string): string {
  const m = MESSAGES[locale]
  if (raw === '充值') return m.toppedUp
  if (raw === '赠送') return m.granted
  return raw
}
