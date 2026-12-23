<script lang="ts">
  import { FULL, HOUR_CELLS, SEGMENT_CELLS } from '../../common/constants'
  import { percent } from '../../common/format'
  import type { BarVisualStyle } from '../../common/types'

  let {
    fillPercent,
    color,
    barStyle = 'smooth',
    thin = false,
    ticks = false,
    opacity = 1,
    title,
  }: {
    fillPercent: number
    color: string
    barStyle?: BarVisualStyle
    thin?: boolean
    ticks?: boolean
    opacity?: number
    title?: string
  } = $props()

  const clamped = $derived(percent(fillPercent))
</script>

{#if barStyle === 'segmented'}
  <div class="seg-grid" class:thin style:color style:opacity {title}>
    {#each Array(SEGMENT_CELLS) as _, idx}
      <span class="seg-cell">
        <span class="bar-fill" style:width={`${percent(clamped * SEGMENT_CELLS - idx * FULL)}%`}></span>
      </span>
    {/each}
  </div>
{:else}
  <div class="bar-track" class:smooth={barStyle === 'smooth'} class:minimal-line={barStyle === 'minimal-line'} class:thin {title}>
    <span class="bar-fill" style:width={`${clamped}%`} style:color style:opacity></span>
    {#if ticks && barStyle === 'smooth'}
      <span class="bar-ruler">{#each Array(HOUR_CELLS) as _}<span></span>{/each}</span>
    {/if}
  </div>
{/if}
