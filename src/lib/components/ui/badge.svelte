<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', children, ...rest } = $props();
</script>

<span
  {...rest}
  class={cn('inline-flex items-center rounded-full border border-border/80 bg-muted/80 px-2.5 py-0.5 text-xs font-semibold', className)}
>
  {@render children?.()}
</span>
