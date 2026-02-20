<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<p {...rest} class={cn('text-sm text-muted-foreground', className)}>
  {@render children?.()}
</p>
