<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<div
  {...rest}
  class={cn(
    'rounded-xl border border-border/80 bg-card/95 text-card-foreground shadow-[0_12px_34px_-20px_hsl(20_52%_12%/.6)] backdrop-blur-md',
    className
  )}
>
  {@render children?.()}
</div>
