<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<h2 {...rest} class={cn('text-lg font-semibold tracking-tight', className)}>
  {@render children?.()}
</h2>
