<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';
  import { getDropdownContext } from './context';

  let { class: className = '', onclick, children, ...rest } = $props();
  const dropdown = getDropdownContext();

  function handleClick(event: MouseEvent): void {
    if (typeof onclick === 'function') {
      onclick(event);
    }
    dropdown.setOpen(false);
  }
</script>

<button
  {...rest}
  role="menuitem"
  onclick={handleClick}
  class={cn('flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-sm hover:bg-muted focus:bg-muted', className)}
>
  {@render children?.()}
</button>
