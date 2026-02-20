<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let {
    pressed = false,
    class: className = '',
    children,
    ...rest
  } = $props();
</script>

<button
  {...rest}
  aria-pressed={pressed}
  class={cn(
    'inline-flex h-9 items-center justify-center rounded-md border border-border px-3 text-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
    pressed ? 'bg-accent text-accent-foreground' : 'bg-background/70 hover:bg-muted',
    className
  )}
>
  {@render children?.()}
</button>
