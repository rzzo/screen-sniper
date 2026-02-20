<svelte:options runes={true} />
<script lang="ts">
  import { getPopoverContext } from './context';

  let { child } = $props();
  const popover = getPopoverContext();

  const triggerProps = {
    onclick: () => popover.setOpen(!popover.open),
    'aria-haspopup': 'dialog',
    'aria-expanded': popover.open
  };
</script>

{@render child?.({ props: triggerProps })}
