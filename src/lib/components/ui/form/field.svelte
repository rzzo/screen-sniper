<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<div {...rest} class={cn('grid gap-1.5', className)}>
  {@render children?.()}
</div>
