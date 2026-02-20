<svelte:options runes={true} />
<script lang="ts">
  import { setTooltipContext } from './context';

  let { open = $bindable(false), children } = $props();

  setTooltipContext({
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
