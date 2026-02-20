<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', value = $bindable(''), ...rest } = $props();
</script>

<textarea
  bind:value
  {...rest}
  class={cn(
    'flex min-h-20 w-full rounded-md border border-border bg-background/80 px-3 py-2 text-sm placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
    className
  )}
></textarea>
