<script lang="ts">
  import { onDestroy } from 'svelte'
  import {
    ALL_SOURCES,
    DRAG_THRESHOLD,
    ORDER_ALPHA,
    ORDER_APIS_FIRST,
    ORDER_SUBS_FIRST,
  } from '../../common/constants'
  import { reorderList } from '../../common/format'
  import { msg } from '../../common/i18n'
  import { PROVIDER_CATALOG } from '../../common/provider_catalog'
  import type { Locale, SortMode, Source } from '../../common/types'
  import { toggleProvider } from '../stores/settings'
  import Icon from './Icon.svelte'
  import Switch from './Switch.svelte'

  const GRIP_SIZE = 15
  const SCROLL_ZONE = 32
  const SCROLL_STEP = 7
  const PRESETS = [
    { label: 'sortPresetSubs', order: ORDER_SUBS_FIRST },
    { label: 'sortPresetApis', order: ORDER_APIS_FIRST },
    { label: 'sortPresetAlpha', order: ORDER_ALPHA },
  ] as const
  const ITEMS = new Map(PROVIDER_CATALOG.map(item => [item.id, item]))

  let { order, enabled, sortMode, locale, onChange }: {
    order: Source[]
    enabled: Source[]
    sortMode: SortMode
    locale: Locale
    onChange: (nextOrder: Source[], nextEnabled: Source[], nextMode: SortMode) => void
  } = $props()

  let container: HTMLDivElement
  let dragging = $state<Source | null>(null)
  let pointer: { id: number; source: Source; start: number } | null = null
  let cursorY = 0
  let frame = 0
  const tr = $derived(msg(locale))

  function reorder(next: readonly Source[]) {
    onChange([...next], next.filter(id => enabled.includes(id)), 'custom')
  }

  function start(event: PointerEvent, source: Source) {
    if (event.button !== 0 || pointer || (event.target as Element).closest('button')) return
    container.setPointerCapture(event.pointerId)
    pointer = { id: event.pointerId, source, start: event.clientY }
  }

  function move(event: PointerEvent) {
    if (!pointer || event.pointerId !== pointer.id) return
    cursorY = event.clientY
    if (!dragging && Math.abs(cursorY - pointer.start) < DRAG_THRESHOLD) return
    dragging = pointer.source
    if (!frame) frame = requestAnimationFrame(updateOrder)
  }

  function updateOrder() {
    frame = 0
    if (!dragging) return
    const bounds = container.getBoundingClientRect()
    const scroll = cursorY < bounds.top + SCROLL_ZONE ? -SCROLL_STEP
      : cursorY > bounds.bottom - SCROLL_ZONE ? SCROLL_STEP : 0
    const previous = container.scrollTop
    container.scrollTop += scroll
    if (previous !== container.scrollTop) frame = requestAnimationFrame(updateOrder)

    const rows = Array.from(container.querySelectorAll<HTMLElement>('[data-source-row]'))
    const from = order.indexOf(dragging)
    const index = rows.findIndex(row => cursorY <= row.getBoundingClientRect().bottom)
    const to = index < 0 ? order.length - 1 : index
    if (from !== to) reorder(reorderList(order, from, to))
  }

  function drop() {
    if (frame) {
      cancelAnimationFrame(frame)
      updateOrder()
    }
    stop()
  }

  function stop() {
    cancelAnimationFrame(frame)
    frame = 0
    pointer = null
    dragging = null
  }

  onDestroy(stop)
</script>

<section class="qs-order">
  <div class="row">
    <h2 class="qs-heading">{tr.visibleOrderTitle}</h2>
    <button type="button" class="qs-link" onclick={() => reorder(ALL_SOURCES)}>
      {tr.sortResetDefault}
    </button>
  </div>
  <div class="qr-seg qs-presets">
    {#each PRESETS as preset}
      <button type="button" class="qr-seg-btn"
        aria-pressed={sortMode === 'custom' && preset.order.every((id, index) => order[index] === id)}
        onclick={() => reorder(preset.order)}>{tr[preset.label]}</button>
    {/each}
    <button type="button" class="qr-seg-btn" aria-pressed={sortMode === 'urgency'}
      onclick={() => onChange(order, enabled, sortMode === 'urgency' ? 'custom' : 'urgency')}>
      {tr.sortPresetUrgency}
    </button>
  </div>
  <p class="qs-note">{sortMode === 'urgency' ? tr.sortUrgencyBadge : tr.dragOrderHint}</p>
  <div class="qs-sort-list qs-scroll" role="list" aria-label={tr.visibleOrderTitle}
    bind:this={container} onpointermove={move} onpointerup={drop} onpointercancel={stop} onlostpointercapture={stop}>
    {#each order as id (id)}
      {@const item = ITEMS.get(id)}
      {#if item}
        <div role="listitem" class="qs-sort-row" class:dragging={dragging === id}
          data-source-row={id} onpointerdown={event => start(event, id)}>
          <Icon name="grip" size={GRIP_SIZE} />
          <span class="qs-name" title={item.displayName}>{item.displayName}</span>
          <span class="qs-pill">{item.kind === 'apiCredit' ? tr.kindApiShort : tr.kindSubShort}</span>
          <Switch checked={enabled.includes(id)} label={item.displayName}
            onchange={() => onChange(order, toggleProvider(order, enabled, id), sortMode)} />
        </div>
      {/if}
    {/each}
  </div>
</section>
