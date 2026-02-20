<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<div {...rest} class={cn('px-2 py-1 text-xs font-semibold text-muted-foreground', className)}>
  {@render children?.()}
</div>
