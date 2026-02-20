<svelte:options runes={true} />
<script lang="ts">
  import { getDialogContext } from '$comp/ui/dialog/context';
  import { cn } from '$lib/utils/cn';

  let {
    side = 'right',
    class: className = '',
    children
  }: { side?: 'right' | 'left'; class?: string; children?: any } = $props();

  const dialog = getDialogContext();

  function closeOnOverlay(event: MouseEvent): void {
    const target = event.target as HTMLElement;
    if (target.dataset.sheetOverlay === 'true') {
      dialog.setOpen(false);
    }
  }
</script>

{#if dialog.open}
  <div
    class="fixed inset-0 z-40 bg-black/45"
    data-sheet-overlay="true"
    role="presentation"
    onclick={closeOnOverlay}
    onkeydown={(event) => event.key === 'Escape' && dialog.setOpen(false)}
  >
    <aside
      class={cn(
        'absolute top-0 h-full w-[min(92vw,420px)] border-l border-border bg-card p-4 shadow-2xl',
        side === 'right' ? 'right-0' : 'left-0 border-r border-l-0',
        className
      )}
    >
      {@render children?.()}
    </aside>
  </div>
{/if}
