<svelte:options runes={true} />
<script lang="ts">
  import { setPopoverContext } from './context';

  let { open = $bindable(false), children } = $props();

  setPopoverContext({
    get open() {
      return open;
    },
    setOpen(next: boolean) {
      open = next;
    }
  });
</script>

<div class="relative inline-flex">
  {@render children?.()}
</div>
