<script lang="ts">
  import type { ProviderSnapshot } from '../../common/types'

  let { provider }: { provider: ProviderSnapshot } = $props()
</script>

<span class="flex items-center gap-2 min-w-0">
  <span class="w-2 h-2 rounded-full shrink-0" data-status={provider.status} style:background={`var(--qr-${provider.status})`}></span>
  <span class="font-semibold shrink-0 whitespace-nowrap" title={provider.displayName}>{provider.displayName}</span>
  {#if provider.planBadge}
    <span class="badge qr-mono truncate max-w-28" title={provider.planBadge}>{provider.planBadge}</span>
  {/if}
</span>
