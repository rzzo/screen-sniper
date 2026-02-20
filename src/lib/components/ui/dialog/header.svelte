<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<div {...rest} class={cn('flex flex-col gap-1.5 text-left', className)}>
  {@render children?.()}
</div>
