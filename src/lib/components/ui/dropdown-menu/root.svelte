<svelte:options runes={true} />
<script lang="ts">
  import { setDropdownContext } from './context';

  let { open = $bindable(false), children } = $props();

  setDropdownContext({
    get open() {
      return open;
    },
    setOpen(next: boolean) {
      open = next;
    }
  });
</script>

<div class="relative inline-block">
  {@render children?.()}
</div>
