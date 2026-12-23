<script lang="ts">
  import { FIVE_HOURS } from '../../common/constants'
  import { available, countdown, health } from '../../common/format'
  import { msg, windowLabel } from '../../common/i18n'
  import type { BarVisualStyle, Locale, TimeWindowQuota } from '../../common/types'
  import UsageBar from './UsageBar.svelte'

  const SECONDARY_OPACITY = 0.62

  let {
    primary,
    secondary,
    now,
    locale,
    barStyle,
  }: {
    primary: TimeWindowQuota | null
    secondary: TimeWindowQuota | null
    now: number
    locale: Locale
    barStyle: BarVisualStyle
  } = $props()

  const tr = $derived(msg(locale))
  const tight = $derived(
    Boolean(secondary && (!primary || available(secondary) < available(primary))),
  )
</script>

<div class="space-y-1.5 qr-mono">
  {#if primary}
    <div class="row">
      <span class="muted w-9 shrink-0">{windowLabel(locale, primary.windowSeconds)}</span>
      <UsageBar
        fillPercent={available(primary)}
        color={`var(--qr-${health(primary)})`}
        {barStyle}
        ticks={primary.windowSeconds === FIVE_HOURS}
        title={`${tr.remainingShort} ${available(primary).toFixed(1)}%`}
      />
      <span class="min-w-[62px] text-right whitespace-nowrap shrink-0" class:muted={!primary.limitReached}>
        ↻ {countdown(primary.resetAt, now)}
      </span>
    </div>
  {/if}
  {#if secondary}
    <div
      class="row"
      style:color={tight ? `var(--qr-${health(secondary)})` : 'var(--qt-text-muted)'}
      title={`${tr.remainingShort} ${available(secondary).toFixed(1)}% · ↻ ${countdown(secondary.resetAt, now)}`}
    >
      <span class="w-9 shrink-0">{windowLabel(locale, secondary.windowSeconds)}</span>
      <UsageBar
        fillPercent={available(secondary)}
        color={tight ? `var(--qr-${health(secondary)})` : 'var(--qt-text-secondary)'}
        {barStyle}
        thin={true}
        opacity={tight ? 1 : SECONDARY_OPACITY}
      />
      <span class="min-w-[62px] text-right whitespace-nowrap shrink-0">
        {primary ? `${Math.round(available(secondary))}%` : `↻ ${countdown(secondary.resetAt, now)}`}
      </span>
    </div>
  {/if}
</div>
