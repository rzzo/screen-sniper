<svelte:options runes={true} />
<script lang="ts">
  import { cn } from '$lib/utils/cn';
  import { getDialogContext } from './context';

  let { class: className = '', children, ...rest } = $props();
  const dialog = getDialogContext();

  function closeOnOverlay(event: MouseEvent): void {
    const target = event.target as HTMLElement;
    if (target.dataset.dialogOverlay === 'true') {
      dialog.setOpen(false);
    }
  }
</script>

{#if dialog.open}
  <div
    class="fixed inset-0 z-40 bg-black/45 p-4"
    data-dialog-overlay="true"
    role="dialog"
    tabindex="-1"
    onclick={closeOnOverlay}
    onkeydown={(event) => event.key === 'Escape' && dialog.setOpen(false)}
  >
    <div
      {...rest}
      class={cn(
        'absolute left-1/2 top-1/2 z-50 w-[min(95vw,640px)] -translate-x-1/2 -translate-y-1/2 rounded-xl border border-border bg-card p-6 shadow-2xl',
        className
      )}
    >
      {@render children?.()}
    </div>
  </div>
{/if}
