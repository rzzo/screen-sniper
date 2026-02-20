<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let {
    checked = $bindable(false),
    disabled = false,
    ariaLabel = 'toggle',
    class: className = ''
  } = $props();

  function toggle(): void {
    if (!disabled) {
      checked = !checked;
    }
  }
</script>

<button
  type="button"
  role="switch"
  aria-label={ariaLabel}
  aria-checked={checked}
  {disabled}
  onclick={toggle}
  class={cn(
    'relative inline-flex h-6 w-11 items-center rounded-full border border-border transition-colors',
    checked ? 'bg-accent' : 'bg-muted',
    disabled && 'cursor-not-allowed opacity-50',
    className
  )}
>
  <span
    class={cn(
      'inline-block h-5 w-5 transform rounded-full bg-white transition-transform',
      checked ? 'translate-x-5' : 'translate-x-0.5'
    )}
  ></span>
</button>
