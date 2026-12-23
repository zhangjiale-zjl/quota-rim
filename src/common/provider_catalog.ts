interface ProviderIdentity {
  id: string
  displayName: string
  shortName: string
  monogram: string
  accent: string
}

interface LocalSubscription {
  kind: 'subscription'
  authMode: 'app-server' | 'cli-cmd'
  pathField: string
  defaultPathHint: string
  supportsDiagnostic: boolean
  currencySymbol: null
}

interface ApiCredit {
  kind: 'apiCredit'
  authMode: 'api-key' | 'admin-key'
  defaultPathHint: null
  supportsDiagnostic: false
  currencySymbol: string
  defaultEnvVar: string
  keyField: string
  presentField: string
  maskField: string
  billing:
    | { mode: 'thresholds'; warning: string; critical: string }
    | { mode: 'budget'; limit: string }
    | null
}

export const PROVIDER_CATALOG = [
  {
    id: 'gpt', displayName: 'GPT / Codex', shortName: 'GPT', monogram: 'G', accent: '#21ba93',
    kind: 'subscription', authMode: 'app-server', pathField: 'codexPath',
    defaultPathHint: '~/.codex/auth.json', supportsDiagnostic: false, currencySymbol: null,
  },
  {
    id: 'agy', displayName: 'Antigravity', shortName: 'Antigravity', monogram: 'A', accent: '#a78bfa',
    kind: 'subscription', authMode: 'cli-cmd', pathField: 'agyPath',
    defaultPathHint: 'agy.exe / agy.cmd', supportsDiagnostic: true, currencySymbol: null,
  },
  {
    id: 'deepseek', displayName: 'DeepSeek API', shortName: 'DeepSeek', monogram: 'D', accent: '#7084ff',
    kind: 'apiCredit', authMode: 'api-key', defaultPathHint: null, supportsDiagnostic: false,
    defaultEnvVar: 'DEEPSEEK_API_KEY',
    currencySymbol: '¥', keyField: 'deepseekKey', presentField: 'hasDeepseekKey', maskField: 'deepseekMask',
    billing: { mode: 'thresholds', warning: 'deepseekWarning', critical: 'deepseekCritical' },
  },
  {
    id: 'openai_api', displayName: 'OpenAI API', shortName: 'OpenAI', monogram: 'O', accent: '#10b7be',
    kind: 'apiCredit', authMode: 'admin-key', defaultPathHint: null, supportsDiagnostic: false,
    defaultEnvVar: 'OPENAI_ADMIN_KEY',
    currencySymbol: '$', keyField: 'openaiKey', presentField: 'hasOpenaiKey', maskField: 'openaiMask',
    billing: { mode: 'budget', limit: 'openaiMonthlyBudgetUsd' },
  },
] as const satisfies readonly (ProviderIdentity & (LocalSubscription | ApiCredit))[]

export type Provider = (typeof PROVIDER_CATALOG)[number]
export type ApiProvider = Extract<Provider, { kind: 'apiCredit' }>
export type ProviderCategory = 'all' | 'subscription' | 'api'

export function orderedProviders(order: readonly Provider['id'][]): Provider[] {
  const rank = new Map(order.map((id, index) => [id, index]))
  return [...PROVIDER_CATALOG].sort((a, b) =>
    (rank.get(a.id) ?? order.length) - (rank.get(b.id) ?? order.length),
  )
}

export function filterProviders<T extends Pick<ProviderIdentity, 'id' | 'displayName' | 'shortName'> & {
  kind: Provider['kind']
}>(items: readonly T[], category: ProviderCategory, query: string): T[] {
  const term = query.trim().toLowerCase()
  const kind = category === 'api' ? 'apiCredit' : category
  return items.filter(item =>
    (kind === 'all' || item.kind === kind) &&
    (!term || [item.displayName, item.shortName, item.id]
      .some(name => name.toLowerCase().includes(term))),
  )
}
