<svelte:options runes={true} />
<script lang="ts">
  let {
    value = $bindable(50),
    min = 0,
    max = 100,
    step = 1,
    class: className = ''
  } = $props();
</script>

<input
  type="range"
  bind:value
  {min}
  {max}
  {step}
  class={[
    'h-2 w-full cursor-pointer appearance-none rounded-full bg-muted accent-accent',
    className
  ]}
/>
