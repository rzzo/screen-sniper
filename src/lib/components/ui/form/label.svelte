<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<label {...rest} class={cn('text-xs font-semibold uppercase tracking-wider text-muted-foreground', className)}>
  {@render children?.()}
</label>
