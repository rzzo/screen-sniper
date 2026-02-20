<svelte:options runes={true} />
<script lang="ts">
  import { setDialogContext } from './context';

  let { open = $bindable(false), children } = $props();

  setDialogContext({
    get open() {
      return open;
    },
    setOpen(next: boolean) {
      open = next;
    }
  });
</script>

{@render children?.()}
