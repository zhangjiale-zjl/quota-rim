import type { ApiProvider, Provider } from './provider_catalog'

export type Source = Provider['id']
export type CredentialSource = 'vault' | 'env'
export type ApiAuthPreference = { source: CredentialSource; envVar: string | null }
export type HealthStatus = 'healthy' | 'caution' | 'critical' | 'authRequired' | 'error' | 'pending'
export type ProviderKind = Provider['kind']
export type BalanceMode = 'prepaidWallet' | 'spendVsBudget'
export type DockSide = 'left' | 'right'
export type DisplayMode = 'minimal' | 'full'
export type SortMode = 'custom' | 'urgency'
export type LanguagePreference = 'auto' | 'zh-CN' | 'en-US'
export type Locale = 'zh-CN' | 'en-US'
export type MaterialKind = 'liquid-glass' | 'frosted' | 'solid-matte' | 'acrylic'
export type BarVisualStyle = 'smooth' | 'segmented' | 'minimal-line'
export type ColorScheme = 'dark' | 'light'

export interface TimeWindowQuota {
  label: string
  windowSeconds: number
  usedPercent: number
  remainingPercent: number
  resetAt: number | null
  limitReached: boolean
}

export interface ModelBucketQuota {
  name: string
  primaryWindow: TimeWindowQuota | null
  secondaryWindow: TimeWindowQuota | null
}

export interface ApiBalanceQuota {
  currency: string
  mode: BalanceMode
  primaryAmount: number
  budgetLimit: number | null
  budgetRemaining: number | null
  usedPercent: number | null
  todayDelta: number | null
  breakdowns: [string, number][]
  isAvailable: boolean
}

export interface ProviderSnapshot extends Omit<ModelBucketQuota, 'name'> {
  id: Source
  displayName: string
  kind: ProviderKind
  planBadge: string | null
  status: HealthStatus
  modelBuckets: ModelBucketQuota[]
  apiBalance: ApiBalanceQuota | null
  credits: number | null
  fetchedAt: number
  errorHint: string | null
  errorCode: string | null
}

export interface AppSnapshot {
  providers: ProviderSnapshot[]
  updatedAt: number | null
}

export interface LocalizedName {
  'zh-CN': string
  'en-US': string
}

export interface MaterialConfig {
  kind: MaterialKind
  blurPx: number
  saturationPct: number
  panelOpacity: number
  radiusPx: number
  borderWidthPx: number
  specularHighlight: boolean
  barStyle: BarVisualStyle
}

export interface ThemePalette {
  panelBg: string
  panelBorder: string
  surfaceHover: string
  divider: string
  textPrimary: string
  textSecondary: string
  textMuted: string
  trackBg: string
  accent: string
  healthy: string
  caution: string
  critical: string
  shadow: string
}

export interface QuotaRimTheme {
  schemaVersion: number
  id: string
  name: LocalizedName
  author: string | null
  colorScheme: ColorScheme
  material: MaterialConfig
  palette: ThemePalette
  builtin: boolean
}

type Billing = NonNullable<ApiProvider['billing']>
type Thresholds = Extract<Billing, { mode: 'thresholds' }>
type Budget = Extract<Billing, { mode: 'budget' }>
type Subscription = Extract<Provider, { kind: 'subscription' }>
type ProviderConfig = Record<Subscription['pathField'], string | null>
  & Record<Thresholds['warning' | 'critical'], number>
  & Record<Budget['limit'], number | null>

export interface Config extends ProviderConfig {
  codexAccount: 'local' | 'separate'
  dockSide: DockSide
  dockYRatio: number
  monitor: string | null
  displayMode: DisplayMode
  fullPanelHeight: number | null
  themeId: string
  language: LanguagePreference
  pollSeconds: number
  apiPollSeconds: number
  apiAuth: Partial<Record<Source, ApiAuthPreference>>
  proxyUrl: string | null
  hideFullscreen: boolean
  notifications: boolean
  lockPosition: boolean
  shortcutEnabled: boolean
  explicitSources: boolean
  enabled: Source[]
  providerOrder: Source[]
  sortMode: SortMode
}

export type KeyStatus = Record<ApiProvider['presentField'], boolean>
  & Record<ApiProvider['maskField'], string | null>
  & { envMasks: Partial<Record<Source, string>> }

export interface DragOutcome {
  dockSide: DockSide
  dockYRatio: number
  monitor: string | null
}

export interface Bootstrap {
  config: Config
  snapshot: AppSnapshot
  keys: KeyStatus | null
  monitors: string[]
  themes: QuotaRimTheme[]
  resolvedLocale: Locale
  detectedTimezone: string
  autostart: boolean
  warning: string | null
}

export type KeyChanges = Record<ApiProvider['keyField'], string | null>

export interface Changes extends KeyChanges {
  config: Config
  autostart: boolean
}
