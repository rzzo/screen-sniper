<svelte:options runes={true} />
<script lang="ts">
  import Root from '$comp/ui/dialog/root.svelte';

  let { open = $bindable(false), children } = $props<{ open?: boolean; children?: any }>();
</script>

<Root bind:open>
  {@render children?.()}
</Root>
