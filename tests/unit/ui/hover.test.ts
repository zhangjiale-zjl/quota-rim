import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { HOVER_MS } from '../../../src/common/constants'
import { Hover } from '../../../src/ui/stores/hover.svelte'

const TWO_CALLS = 2

beforeEach(() => { vi.useFakeTimers() })
afterEach(() => { vi.useRealTimers() })

it('快速掠过胶囊不展开', () => {
  const update = vi.fn()
  const hover = new Hover(update)
  hover.enter(false)
  expect(hover.pending).toBe(true)
  vi.advanceTimersByTime(HOVER_MS - 1)
  hover.leave(false, false, false)
  expect(hover.pending).toBe(false)
  vi.runAllTimers()
  expect(update).not.toHaveBeenCalled()
})

it('驻留后展开，光标离开立即触发收起', () => {
  const update = vi.fn()
  const hover = new Hover(update)
  hover.enter(false)
  vi.advanceTimersByTime(HOVER_MS)
  expect(hover.pending).toBe(false)
  expect(update).toHaveBeenCalledWith(true)
  hover.leave(true, false, false)
  expect(update).toHaveBeenLastCalledWith(false)
  expect(update).toHaveBeenCalledTimes(TWO_CALLS)
})

it('钉选或设置页保持展开', () => {
  const update = vi.fn()
  const hover = new Hover(update)
  hover.leave(true, true, false)
  vi.runAllTimers()
  hover.leave(true, false, true)
  vi.runAllTimers()
  expect(update).not.toHaveBeenCalled()
})

it('拖拽或快捷菜单取消待展开状态', () => {
  const update = vi.fn()
  const hover = new Hover(update)
  hover.enter(false)
  hover.cancel()
  expect(hover.pending).toBe(false)
  hover.enter(true)
  expect(hover.pending).toBe(false)
  vi.runAllTimers()
  expect(update).not.toHaveBeenCalled()
})
