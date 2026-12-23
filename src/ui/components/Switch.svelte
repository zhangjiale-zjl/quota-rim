<script lang="ts">
  let { checked, label, onchange, id }: {
    checked: boolean
    label: string
    onchange: (checked: boolean) => void
    id?: string
  } = $props()
</script>

<button type="button" role="switch" class="qr-switch" {id} aria-label={label}
  aria-checked={checked} onclick={() => onchange(!checked)}></button>
