<script lang="ts">
  import { money, percent } from '../../common/format'
  import { breakdownLabel, msg } from '../../common/i18n'
  import type { BarVisualStyle, Locale, ProviderSnapshot } from '../../common/types'
  import ProviderTitle from './ProviderTitle.svelte'
  import UsageBar from './UsageBar.svelte'

  let {
    provider,
    locale,
    barStyle,
  }: {
    provider: ProviderSnapshot
    locale: Locale
    barStyle: BarVisualStyle
  } = $props()

  const api = $derived(provider.apiBalance)
  const tr = $derived(msg(locale))
  const color = $derived(`var(--qr-${provider.status})`)
</script>

{#if api}
  <article class="qr-full-item space-y-1.5">
    <div class="row">
      <ProviderTitle {provider} />
      <span class="qr-mono text-xs font-semibold shrink-0" style:color>{money(api.primaryAmount, api.currency)}</span>
    </div>
    {#if api.mode === 'prepaidWallet'}
      <div class="row qr-mono dim">
        <span class="truncate">
          {api.breakdowns.map(([name, amount]) => `${breakdownLabel(locale, name)} ${money(amount, api.currency)}`).join(' · ')}
        </span>
        <span class="shrink-0" style:color>
          {!api.isAvailable ? tr.walletUnavailable : provider.status === 'healthy' ? tr.walletAvailable : tr.statusLabels[provider.status]}
        </span>
      </div>
    {:else}
      {#if api.budgetLimit !== null && api.usedPercent !== null}
        <div class="row qr-mono muted">
          <span class="shrink-0">{tr.budgetLabel} {money(api.budgetLimit)}</span>
          <UsageBar fillPercent={percent(api.usedPercent)} {color} {barStyle} thin={true} />
          <span class="shrink-0">{Math.round(api.usedPercent)}%</span>
        </div>
      {/if}
      <div class="row qr-mono dim">
        <span>{tr.todayLabel} {(api.todayDelta ?? 0) >= 0 ? '+' : ''}{money(api.todayDelta ?? 0)}</span>
        <span>{api.budgetRemaining !== null ? `${tr.budgetRemainingLabel} ${money(api.budgetRemaining)}` : tr.monthUtcSpend}</span>
      </div>
    {/if}
  </article>
{/if}
