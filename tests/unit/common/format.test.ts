import { describe, expect, it } from 'vitest'
import { CAUTION, CRITICAL, DAY, FIVE_HOURS, FULL, HOUR, MINUTE } from '../../../src/common/constants'
import { computePace, countdown, health, headlineWindow, interval, money, percent } from '../../../src/common/format'
import { result } from '../../../src/common/result'

const WALLET = 84.2
const OVERSPEND = 120
const COUNTDOWN_SECONDS = 9
const FAST_USED_PCT = 50
const PLENTY_USED_PCT = 10
const FOUR_HOURS = 14_400
const HALF_ELAPSED_REMAINING = 9_000
const track = (remainingPercent: number, limitReached = false) => ({
  label: '5h', windowSeconds: FIVE_HOURS, resetAt: null,
  usedPercent: FULL - remainingPercent, remainingPercent, limitReached,
})

describe('计时和额度格式', () => {
  it('周限额耗尽时优先提示，恢复后显示主窗口', () => {
    const primaryWindow = track(FULL)
    const secondaryWindow = track(0, true)
    expect(headlineWindow({ primaryWindow, secondaryWindow })).toBe(secondaryWindow)
    expect(headlineWindow({ primaryWindow, secondaryWindow: track(CAUTION) })).toBe(primaryWindow)
  })
  it('保持倒计时补零，按单位切换', () => {
    expect(countdown(HOUR + MINUTE, 0)).toBe('1h 01m')
    expect(countdown(MINUTE + COUNTDOWN_SECONDS, 0)).toBe('1m 09s')
    expect(countdown(DAY + HOUR, 0)).toBe('1d 01h')
    expect(countdown(null, 0)).toBe('—')
    expect(countdown(0, HOUR)).toBe('0m 00s')
    expect(interval(MINUTE)).toBe('1m')
  })
  it('金额使用固定精度，轨道不溢出', () => {
    expect(money(WALLET, 'CNY')).toBe('¥84.20')
    expect(money(1)).toBe('$1.00')
    expect(percent(OVERSPEND)).toBe(FULL)
    expect(percent(-1)).toBe(0)
  })
  it('按原型边界及服务端限流状态标色', () => {
    expect(health(track(CAUTION + 1))).toBe('healthy')
    expect(health(track(CAUTION))).toBe('caution')
    expect(health(track(CRITICAL))).toBe('critical')
    expect(health(track(FULL, true))).toBe('critical')
  })
  it('按窗口耗时比预测消耗速率与预计耗尽时间', () => {
    const fast = computePace(
      { label: '5h', windowSeconds: FIVE_HOURS, usedPercent: FAST_USED_PCT, remainingPercent: FAST_USED_PCT, resetAt: FOUR_HOURS, limitReached: false },
      0,
    )
    expect(fast?.state).toBe('fast')
    expect(fast?.etaSeconds).toBe(HOUR)
    const plenty = computePace(
      { label: '5h', windowSeconds: FIVE_HOURS, usedPercent: PLENTY_USED_PCT, remainingPercent: FULL - PLENTY_USED_PCT, resetAt: HALF_ELAPSED_REMAINING, limitReached: false },
      0,
    )
    expect(plenty?.state).toBe('plenty')
    expect(plenty?.etaSeconds).toBeNull()
  })
})

it('将成功值及拒绝原因显式区分', async () => {
  expect(await result(Promise.resolve(1))).toEqual({ ok: true, value: 1 })
  expect(await result(Promise.reject('offline'))).toEqual({ ok: false, error: 'offline' })
})
