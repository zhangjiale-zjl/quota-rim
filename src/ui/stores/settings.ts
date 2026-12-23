import { DIGITS, MAX_REFRESH_MINUTES, MIN_REFRESH_MINUTES, MONEY_STEP } from '../../common/constants'
import { PROVIDER_CATALOG } from '../../common/provider_catalog'
import type { Config, KeyChanges, Source } from '../../common/types'

export type KeyDrafts = Record<keyof KeyChanges, { value: string; remove: boolean }>

const API_PROVIDERS = PROVIDER_CATALOG.filter(item => item.kind === 'apiCredit')
const MAX_ENV_NAME = 128

export function emptyKeyDrafts(): KeyDrafts {
  return Object.fromEntries(
    API_PROVIDERS.map(({ keyField }) => [keyField, { value: '', remove: false }]),
  ) as KeyDrafts
}

export function keyChanges(drafts: KeyDrafts, apiAuth: Config['apiAuth'] = {}): KeyChanges {
  return Object.fromEntries(API_PROVIDERS.map(({ id, keyField }) => {
    if (apiAuth[id]?.source === 'env') return [keyField, null]
    const edit = drafts[keyField]
    return [keyField, edit.remove ? '' : clean(edit.value)]
  })) as KeyChanges
}

export function clean(value: string | null) {
  return value?.trim() || null
}

export function validEnvVar(name: string | null): boolean {
  return !!name && name.length <= MAX_ENV_NAME && /^[A-Za-z_][A-Za-z0-9_]*$/.test(name)
}

export function normalizedConfig(draft: Config): Config {
  const config = { ...draft, apiAuth: { ...draft.apiAuth }, proxyUrl: clean(draft.proxyUrl) }
  if (clean(draft.codexPath)) config.codexAccount = 'local'
  for (const item of PROVIDER_CATALOG) {
    if (item.kind === 'subscription') {
      config[item.pathField] = clean(draft[item.pathField])
      continue
    }
    const auth = draft.apiAuth[item.id]
    if (auth) config.apiAuth[item.id] = { ...auth, envVar: clean(auth.envVar) }
    if (item.billing?.mode === 'budget') config[item.billing.limit] ??= null
  }
  return config
}

export function proxyHost(value: string | null): string | null {
  if (!value || !/^https?:\/\//i.test(value) || !URL.canParse(value)) return null
  const url = new URL(value)
  if (url.username || url.password || url.pathname !== '/' || /[?#]/.test(value)) return null
  return url.host
}

function validMoney(value: number) {
  return Number.isFinite(value) && value >= 0 && Number(value.toFixed(DIGITS)) === value
}

// Fields in other tabs and unmounted inspectors still participate in validation.
export function invalidField(config: Config, subMinutes: number, apiMinutes: number) {
  if ([subMinutes, apiMinutes].some(minutes => !Number.isInteger(minutes) ||
      minutes < MIN_REFRESH_MINUTES || minutes > MAX_REFRESH_MINUTES)) return 'invalidInterval'
  if (config.proxyUrl && !proxyHost(config.proxyUrl)) return 'invalidProxy'
  for (const { id, billing } of API_PROVIDERS) {
    const auth = config.apiAuth[id]
    if (auth && (auth.source === 'env' || auth.envVar !== null) && !validEnvVar(auth.envVar)) return 'invalidEnvVar'
    if (billing?.mode === 'thresholds') {
      const warning = config[billing.warning]
      const critical = config[billing.critical]
      if (!validMoney(warning) || !validMoney(critical) || critical > warning) return 'invalidMoney'
    } else if (billing?.mode === 'budget') {
      const budget = config[billing.limit]
      if (budget !== null && (!validMoney(budget) || budget < MONEY_STEP)) return 'invalidMoney'
    }
  }
  return null
}

export function toggleProvider(order: Source[], enabled: Source[], id: Source): Source[] {
  const next = new Set(enabled)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  return order.filter(item => next.has(item))
}

function plainObject(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && Object.getPrototypeOf(value) === Object.prototype
}

function sameValue(value: unknown, original: unknown): boolean {
  if (value === original) return true
  if (Array.isArray(value) && Array.isArray(original)) {
    return value.length === original.length && value.every((item, index) => sameValue(item, original[index]))
  }
  if (!plainObject(value) || !plainObject(original)) return false
  const keys = Object.keys(value)
  return keys.length === Object.keys(original).length &&
    keys.every(key => Object.hasOwn(original, key) && sameValue(value[key], original[key]))
}

export function hasChanges<T extends object>(base: T, draft: T): boolean {
  return !sameValue(base, draft)
}

// Keep unsaved edits while the HUD, tray or drag handler updates other preferences.
export function mergeDraft<T extends object>(base: T, draft: T, current: T): T {
  const merged = { ...current }
  for (const key of Object.keys({ ...base, ...draft }) as (keyof T)[]) {
    const before = base[key]
    const edit = draft[key]
    const incoming = current[key]
    if (sameValue(edit, before)) continue
    if (!Object.hasOwn(draft, key)) delete merged[key]
    else if (plainObject(before) && plainObject(edit) && plainObject(incoming)) {
      merged[key] = mergeDraft(before, edit, incoming)
    } else merged[key] = edit
  }
  return merged
}
