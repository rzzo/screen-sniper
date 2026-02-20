<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';
  import { getDropdownContext } from './context';

  let { class: className = '', align = 'start', children, ...rest } = $props();

  const dropdown = getDropdownContext();
</script>

{#if dropdown.open}
  <div
    role="menu"
    {...rest}
    class={cn(
      'absolute top-[calc(100%+8px)] z-50 min-w-44 rounded-md border border-border bg-card p-1 shadow-xl',
      align === 'end' ? 'right-0' : 'left-0',
      className
    )}
  >
    {@render children?.()}
  </div>
{/if}
