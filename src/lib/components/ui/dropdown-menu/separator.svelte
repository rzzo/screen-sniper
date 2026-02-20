<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let { class: className = '', ...rest } = $props();
</script>

<hr {...rest} class={cn('my-1 h-px border-0 bg-border', className)} />
