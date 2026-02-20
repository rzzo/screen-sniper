<svelte:options runes={true} />
<script lang="ts">
  import { getDialogContext } from './context';

  let { child } = $props();
  const dialog = getDialogContext();

  const triggerProps = {
    onclick: () => dialog.setOpen(true),
    'aria-haspopup': 'dialog'
  };
</script>

{@render child?.({ props: triggerProps })}
