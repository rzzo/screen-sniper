<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';
  import { getTooltipContext } from './context';

  let { class: className = '', children, ...rest } = $props();
  const tooltip = getTooltipContext();
</script>

{#if tooltip.open}
  <div
    {...rest}
    role="tooltip"
    class={cn(
      'absolute -top-9 left-1/2 z-50 -translate-x-1/2 whitespace-nowrap rounded-md bg-foreground px-2 py-1 text-xs text-background shadow-md',
      className
    )}
  >
    {@render children?.()}
  </div>
{/if}
