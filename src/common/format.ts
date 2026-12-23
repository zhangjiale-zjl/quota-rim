import {
  CAUTION,
  COMPACT_DIGITS,
  COMPACT_THRESHOLD,
  CRITICAL,
  DAY,
  DIGITS,
  FULL,
  HOUR,
  MIN_PACE_ELAPSED_SECS,
  MIN_PACE_USED_PCT,
  MINUTE,
  PACE_FAST_RATIO,
  PACE_STEADY_RATIO,
  SECOND_MS,
} from './constants'
import type { HealthStatus, ProviderSnapshot, Source, TimeWindowQuota } from './types'

const STATUS_URGENCY: Record<HealthStatus, number> = {
  critical: 5,
  caution: 4,
  authRequired: 3,
  error: 3,
  healthy: 2,
  pending: 1,
}
const URGENCY_MULTIPLIER = FULL + 1

export const nowSeconds = () => Math.floor(Date.now() / SECOND_MS)
const padded = (n: number) => String(n).padStart(DIGITS, '0')

export function countdown(reset: number | null, now: number): string {
  if (reset === null) return '—'
  const left = Math.max(0, Math.floor(reset - now))
  const hours = Math.floor(left / HOUR)
  const minutes = Math.floor((left % HOUR) / MINUTE)
  if (left >= DAY) return `${Math.floor(left / DAY)}d ${padded(hours % (DAY / HOUR))}h`
  if (hours) return `${hours}h ${padded(minutes)}m`
  return `${minutes}m ${padded(left % MINUTE)}s`
}

export function money(value: number, currency = 'USD'): string {
  return (currency === 'CNY' ? '¥' : '$') + value.toFixed(DIGITS)
}

export function compactMoney(value: number, currency = 'USD'): string {
  const digits = Math.abs(value) >= COMPACT_THRESHOLD ? COMPACT_DIGITS : DIGITS
  return (currency === 'CNY' ? '¥' : '$') + value.toFixed(digits)
}

export const percent = (value: number) => Math.max(0, Math.min(FULL, value))
export const available = (track: TimeWindowQuota) =>
  track.limitReached ? 0 : track.remainingPercent

export function health(track: TimeWindowQuota): HealthStatus {
  const remaining = available(track)
  return remaining <= CRITICAL ? 'critical' : remaining <= CAUTION ? 'caution' : 'healthy'
}

export function interval(seconds: number): string {
  return seconds % MINUTE ? `${seconds}s` : `${seconds / MINUTE}m`
}

export type PaceState = 'fast' | 'steady' | 'plenty'

export interface PaceEstimate {
  state: PaceState
  etaSeconds: number | null
}

export function computePace(track: TimeWindowQuota, now: number): PaceEstimate | null {
  if (track.limitReached || track.resetAt === null || track.windowSeconds <= 0) return null
  if (track.usedPercent < MIN_PACE_USED_PCT || track.usedPercent >= FULL) return null
  const remainingSec = Math.max(0, Math.floor(track.resetAt - now))
  if (remainingSec <= 0 || remainingSec >= track.windowSeconds) return null
  const elapsedSec = track.windowSeconds - remainingSec
  if (elapsedSec < MIN_PACE_ELAPSED_SECS) return null
  const elapsedPct = (elapsedSec / track.windowSeconds) * FULL
  if (elapsedPct <= 0) return null
  const ratio = track.usedPercent / elapsedPct
  if (ratio >= PACE_FAST_RATIO) {
    const etaSeconds = Math.round(((FULL - track.usedPercent) / track.usedPercent) * elapsedSec)
    return { state: 'fast', etaSeconds }
  }
  if (ratio >= PACE_STEADY_RATIO) {
    return { state: 'steady', etaSeconds: null }
  }
  return { state: 'plenty', etaSeconds: null }
}

export function reorderList<T>(items: T[], fromIndex: number, toIndex: number): T[] {
  if (
    fromIndex < 0 ||
    fromIndex >= items.length ||
    toIndex < 0 ||
    toIndex >= items.length ||
    fromIndex === toIndex
  ) {
    return items
  }
  const next = [...items]
  const [moved] = next.splice(fromIndex, 1)
  next.splice(toIndex, 0, moved)
  return next
}

export function headlineWindow(p: Pick<ProviderSnapshot, 'primaryWindow' | 'secondaryWindow'>) {
  return p.secondaryWindow?.limitReached ? p.secondaryWindow : p.primaryWindow ?? p.secondaryWindow
}

function providerUrgencyScore(p: ProviderSnapshot): number {
  const rank = STATUS_URGENCY[p.status] * URGENCY_MULTIPLIER
  const win = headlineWindow(p)
  if (win) return rank + (win.limitReached ? FULL : win.usedPercent)
  if (p.apiBalance?.usedPercent !== null && p.apiBalance?.usedPercent !== undefined) {
    return rank + percent(p.apiBalance.usedPercent)
  }
  return rank
}

export function sortByUrgency(providers: ProviderSnapshot[]): ProviderSnapshot[] {
  return [...providers].sort((a, b) => providerUrgencyScore(b) - providerUrgencyScore(a))
}

export function moveOrderItem(order: Source[], index: number, delta: number): Source[] {
  return reorderList(order, index, index + delta)
}
