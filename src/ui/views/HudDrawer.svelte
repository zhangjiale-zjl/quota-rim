<script lang="ts">
  import { onMount } from 'svelte'
  import { SECOND_MS, SHORT_NAMES } from '../../common/constants'
  import {
    available,
    compactMoney,
    computePace,
    countdown,
    headlineWindow,
    interval,
    nowSeconds,
    percent,
  } from '../../common/format'
  import { errorText, msg, windowLabel } from '../../common/i18n'
  import type { BarVisualStyle, Bootstrap, Locale, ProviderSnapshot, Source } from '../../common/types'
  import ApiCard from '../components/ApiCard.svelte'
  import ProviderTitle from '../components/ProviderTitle.svelte'
  import SubscriptionCard from '../components/SubscriptionCard.svelte'
  import UsageBar from '../components/UsageBar.svelte'

  const WALLET_HEALTHY_RATIO = 18
  const WALLET_CAUTION_RATIO = 75
  const WALLET_CRITICAL_RATIO = 94

  let {
    data,
    locale,
    barStyle,
    settings,
  }: {
    data: Bootstrap
    locale: Locale
    barStyle: BarVisualStyle
    settings: (tab?: 'themes' | 'display' | 'sources' | Source) => void
  } = $props()

  let now = $state(nowSeconds())
  const tr = $derived(msg(locale))
  const minimal = $derived(data.config.displayMode === 'minimal')
  const providers = $derived(data.snapshot.providers)
  const subscriptions = $derived(providers.filter(p => p.kind === 'subscription'))
  const apis = $derived(providers.filter(p => p.kind === 'apiCredit'))

  onMount(() => {
    const timer = setInterval(() => { now = nowSeconds() }, SECOND_MS)
    return () => clearInterval(timer)
  })

  function minimalRatio(p: ProviderSnapshot): number {
    if (p.errorHint || p.status === 'pending') return 0
    if (p.kind === 'subscription') {
      const win = headlineWindow(p)
      return win ? available(win) : 0
    }
    const api = p.apiBalance
    if (!api) return 0
    if (api.usedPercent !== null) return percent(api.usedPercent)
    if (p.status === 'critical') return WALLET_CRITICAL_RATIO
    if (p.status === 'caution') return WALLET_CAUTION_RATIO
    return WALLET_HEALTHY_RATIO
  }

  function minimalReadout(p: ProviderSnapshot): string {
    if (p.status === 'pending') return '…'
    if (p.errorHint) return tr.statusLabels[p.status]
    if (p.kind === 'subscription') {
      const win = headlineWindow(p)
      if (!win) return '—'
      if (win.limitReached) return tr.limitReached
      return `${Math.round(available(win))}%`
    }
    const api = p.apiBalance
    if (!api) return '—'
    return compactMoney(api.primaryAmount, api.currency)
  }

  function minimalTooltip(p: ProviderSnapshot): string {
    if (p.errorHint) return errorText(locale, p.errorCode, p.errorHint)
    if (p.kind === 'subscription') {
      const win = headlineWindow(p)
      if (!win) return p.displayName
      const pace = computePace(win, now)
      const paceSuffix =
        pace?.state === 'fast' && pace.etaSeconds !== null
          ? ` · ${tr.paceFastPrefix}${countdown(now + pace.etaSeconds, now)}${tr.paceFastSuffix}`
          : ''
      return `${p.displayName} · ${windowLabel(locale, win.windowSeconds)} ${tr.remainingShort} ${Math.round(available(win))}% (↻ ${countdown(win.resetAt, now)})${paceSuffix}`
    }
    return p.displayName
  }
</script>

{#snippet fullCard(p: ProviderSnapshot)}
  {#if p.errorHint || p.status === 'pending'}
    <article class="qr-full-item space-y-1.5">
      <div class="row">
        <ProviderTitle provider={p} />
        <span class="qr-mono" style:color={`var(--qr-${p.status})`}>{tr.statusLabels[p.status]}</span>
      </div>
      {#if p.errorHint}
        <button class="text-left muted hover:underline leading-5" onclick={() => settings(p.id)}>
          {errorText(locale, p.errorCode, p.errorHint)} ›
        </button>
      {/if}
    </article>
  {:else if p.kind === 'subscription'}
    <SubscriptionCard provider={p} {now} {locale} {barStyle} />
  {:else}
    <ApiCard provider={p} {locale} {barStyle} />
  {/if}
{/snippet}

{#if !providers.length}
  <main class="qr-empty flex-1 min-h-0 px-3 py-1 flex flex-col items-center justify-center text-center gap-1">
    <p class="dim leading-relaxed">{tr.emptyEnabled}</p>
    <button class="pill-btn font-medium" onclick={() => settings('sources')}>{tr.addServices}</button>
  </main>
{:else if minimal}
  <main class="qr-scroll overflow-y-auto flex-1 px-2 py-1.5 space-y-0.5">
    {#each providers as p (p.id)}
      {@const color = `var(--qr-${p.status})`}
      {@const actionable = Boolean(p.errorHint)}
      {#snippet rowContent()}
        <span class="flex items-center gap-2 w-[88px] shrink-0 min-w-max">
          <span class="w-1.5 h-1.5 rounded-full shrink-0" data-status={p.status} style:background={color}></span>
          <span class="font-medium whitespace-nowrap">{SHORT_NAMES[p.id]}</span>
        </span>
        <span class="flex-1 min-w-0">
          <UsageBar fillPercent={minimalRatio(p)} {color} {barStyle} thin={true} />
        </span>
        <span
          class="w-[54px] text-right shrink-0 qr-mono font-semibold"
          style:color={!actionable && p.status === 'healthy' ? 'var(--qt-text-primary)' : color}
        >
          {minimalReadout(p)}
        </span>
      {/snippet}
      {#if actionable}
        <button
          class="qr-row actionable w-full px-2.5 py-2 flex items-center gap-2.5 text-left"
          title={minimalTooltip(p)}
          onclick={() => settings(p.id)}
        >
          {@render rowContent()}
        </button>
      {:else}
        <div
          class="qr-row w-full px-2.5 py-2 flex items-center gap-2.5 text-left"
          title={minimalTooltip(p)}
        >
          {@render rowContent()}
        </div>
      {/if}
    {/each}
  </main>
{:else}
  <main class="qr-scroll overflow-y-auto flex-1 px-3 py-2.5 space-y-3">
    {#if subscriptions.length}
      <section class="space-y-1.5">
        <h2 class="row px-1 dim font-medium tracking-wide">
          <span>{tr.subscriptionsSection}</span>
          <span class="qr-mono">{tr.windowsCaption}</span>
        </h2>
        {#each subscriptions as p (p.id)}
          {@render fullCard(p)}
        {/each}
      </section>
    {/if}
    {#if apis.length}
      <section class="space-y-1.5">
        <h2 class="row px-1 dim font-medium tracking-wide">
          <span>{tr.apiSection}</span>
          <button class="accent hover:underline" onclick={() => settings('sources')}>{tr.configureKeys}</button>
        </h2>
        {#each apis as p (p.id)}
          {@render fullCard(p)}
        {/each}
      </section>
    {/if}
  </main>
{/if}

<footer class="row px-3.5 py-2 hairline dim qr-mono shrink-0">
  <span>
    {#if minimal}
      {tr.refreshEveryPrefix}{interval(data.config.pollSeconds)}{tr.refreshEverySuffix}
    {:else if data.snapshot.updatedAt === null}
      {tr.waitingSync} · {interval(data.config.pollSeconds)}
    {:else}
      {Math.max(0, now - data.snapshot.updatedAt)}{tr.updatedAgoSuffix} · {interval(data.config.pollSeconds)}
    {/if}
  </span>
  <span>{data.config.dockSide === 'left' ? tr.sideLeftShort : tr.sideRightShort}</span>
</footer>
