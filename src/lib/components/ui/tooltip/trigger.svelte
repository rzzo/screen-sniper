<svelte:options runes={true} />
<script lang="ts">
  import { getTooltipContext } from './context';

  let { child } = $props();
  const tooltip = getTooltipContext();

  const triggerProps = {
    onmouseenter: () => tooltip.setOpen(true),
    onmouseleave: () => tooltip.setOpen(false),
    onfocus: () => tooltip.setOpen(true),
    onblur: () => tooltip.setOpen(false)
  };
</script>

{@render child?.({ props: triggerProps })}
