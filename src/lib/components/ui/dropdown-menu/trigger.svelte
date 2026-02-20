<svelte:options runes={true} />
<script lang="ts">
  import { getDropdownContext } from './context';

  let { child } = $props();
  const dropdown = getDropdownContext();

  const triggerProps = {
    onclick: () => dropdown.setOpen(!dropdown.open),
    'aria-haspopup': 'menu',
    'aria-expanded': dropdown.open
  };
</script>

{@render child?.({ props: triggerProps })}
