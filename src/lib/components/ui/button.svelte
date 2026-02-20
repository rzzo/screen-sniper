<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';

  let {
    variant = 'default',
    size = 'default',
    class: className = '',
    disabled = false,
    type = 'button' as 'button' | 'submit' | 'reset',
    children,
    ...rest
  } = $props();

  const base =
    'inline-flex items-center justify-center gap-2 rounded-md text-sm font-medium transition-all focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-45';

  const variants: Record<string, string> = {
    default: 'bg-accent text-accent-foreground hover:bg-accent/90',
    secondary: 'bg-muted text-foreground hover:bg-muted/80',
    ghost: 'hover:bg-muted/80 text-foreground',
    outline: 'border border-border bg-transparent hover:bg-muted/60',
    destructive: 'bg-destructive text-destructive-foreground hover:bg-destructive/90'
  };

  const sizes: Record<string, string> = {
    default: 'h-10 px-4 py-2',
    sm: 'h-8 px-3 text-xs',
    icon: 'h-9 w-9'
  };
</script>

<button
  {...rest}
  {disabled}
  {type}
  class={cn(base, variants[variant], sizes[size], className)}
>
  {@render children?.()}
</button>
