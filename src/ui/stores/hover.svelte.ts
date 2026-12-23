import { HOVER_MS } from '../../common/constants'

export class Hover {
  private timer = $state.raw<ReturnType<typeof setTimeout>>()

  constructor(private change: (expanded: boolean) => void) {}

  get pending() {
    return this.timer !== undefined
  }

  cancel() {
    clearTimeout(this.timer)
    this.timer = undefined
  }

  enter(expanded: boolean) {
    this.cancel()
    if (expanded) return
    this.timer = setTimeout(() => {
      this.timer = undefined
      this.change(true)
    }, HOVER_MS)
  }

  leave(expanded: boolean, pinned: boolean, settings: boolean) {
    this.cancel()
    if (expanded && !pinned && !settings) this.change(false)
  }
}
