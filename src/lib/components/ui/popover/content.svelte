<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';
  import { getPopoverContext } from './context';

  let { class: className = '', children, ...rest } = $props();
  const popover = getPopoverContext();
</script>

{#if popover.open}
  <div
    {...rest}
    class={cn(
      'absolute left-0 top-[calc(100%+8px)] z-50 min-w-64 rounded-md border border-border bg-card p-3 shadow-xl',
      className
    )}
  >
    {@render children?.()}
  </div>
{/if}
