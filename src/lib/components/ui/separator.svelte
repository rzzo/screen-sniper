<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', ...rest } = $props();
</script>

<hr {...rest} class={cn('h-px w-full border-0 bg-border/80', className)} />
