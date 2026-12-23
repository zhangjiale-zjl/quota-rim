<script lang="ts">
  import { slide } from 'svelte/transition'
  import { SLIDE_MS } from '../../common/constants'
  import { available, computePace, countdown, headlineWindow } from '../../common/format'
  import { msg } from '../../common/i18n'
  import type { BarVisualStyle, Locale, ProviderSnapshot } from '../../common/types'
  import ChronometerBar from './ChronometerBar.svelte'
  import ProviderTitle from './ProviderTitle.svelte'

  let {
    provider,
    now,
    locale,
    barStyle,
  }: {
    provider: ProviderSnapshot
    now: number
    locale: Locale
    barStyle: BarVisualStyle
  } = $props()

  let expanded = $state(false)
  const tr = $derived(msg(locale))
  const hasBuckets = $derived(provider.modelBuckets.length > 0)
  const primary = $derived(provider.primaryWindow)
  const secondary = $derived(provider.secondaryWindow)
  const headline = $derived(headlineWindow(provider))
  const pace = $derived(primary ? computePace(primary, now) : null)
</script>

<article class="qr-full-item space-y-2">
  <button
    class="block w-full text-left"
    disabled={!hasBuckets}
    aria-expanded={hasBuckets ? expanded : undefined}
    onclick={() => { expanded = !expanded }}
  >
    <span class="row">
      <ProviderTitle {provider} />
      <span class="flex gap-1.5 items-center shrink-0 qr-mono font-semibold" style:color={`var(--qr-${provider.status})`}>
        {#if headline?.limitReached}
          <span class="rounded px-1.5 py-0.5" style="background:var(--qt-critical-soft)">{tr.limitReached}</span>
        {:else if headline}
          {tr.remainingShort} {Math.round(available(headline))}%
        {/if}
        {#if hasBuckets}<span class="dim transition-transform" class:rotate-90={expanded}>▸</span>{/if}
      </span>
    </span>
  </button>

  <ChronometerBar {primary} {secondary} {now} {locale} {barStyle} />

  {#if pace || provider.credits !== null}
    <div class="row dim qr-mono">
      <span>
        {#if pace}
          {#if pace.state === 'fast' && pace.etaSeconds !== null}
            <span style="color:var(--qt-caution)">
              {tr.paceFastPrefix}{countdown(now + pace.etaSeconds, now)}{tr.paceFastSuffix}
            </span>
          {:else if pace.state === 'steady'}
            {tr.paceSteady}
          {:else}
            {tr.pacePlenty}
          {/if}
        {/if}
      </span>
      {#if provider.credits !== null}
        <span>{tr.creditsLabel} {provider.credits}</span>
      {/if}
    </div>
  {/if}

  {#if expanded && hasBuckets}
    <div class="hairline pt-2 space-y-2" transition:slide={{ duration: SLIDE_MS }}>
      {#each provider.modelBuckets as bucket}
        {@const bucketWindow = headlineWindow(bucket)}
        <div class="space-y-1">
          <div class="row muted">
            <span class="truncate" title={bucket.name}>{bucket.name}</span>
            {#if bucketWindow}
              <span class="qr-mono shrink-0">{tr.remainingShort} {Math.round(available(bucketWindow))}%</span>
            {/if}
          </div>
          <ChronometerBar primary={bucket.primaryWindow} secondary={bucket.secondaryWindow} {now} {locale} {barStyle} />
        </div>
      {/each}
    </div>
  {/if}
</article>
