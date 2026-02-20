<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', type = 'text', value = $bindable(''), ...rest } = $props();
</script>

<input
  {type}
  bind:value
  {...rest}
  class={cn(
    'flex h-10 w-full rounded-md border border-border bg-background/80 px-3 py-2 text-sm placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
    className
  )}
/>
