<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<div {...rest} class={cn('mt-4 flex items-center justify-end gap-2', className)}>
  {@render children?.()}
</div>
