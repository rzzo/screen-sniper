<svelte:options runes={true} />
<script lang="ts">
  import ImageIcon from 'lucide-svelte/icons/image';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import Copy from 'lucide-svelte/icons/copy';
  import FolderDown from 'lucide-svelte/icons/folder-down';

  import * as Sheet from '$comp/ui/sheet';
  import Button from '$comp/ui/button.svelte';
  import ScrollArea from '$comp/ui/scroll-area.svelte';
  import type { CaptureRecord } from '$lib/types/domain';

  let {
    open = $bindable(false),
    captures,
    selectedCaptureId,
    onSelectCapture,
    onDeleteCapture,
    onExport
  }: {
    open?: boolean;
    captures: CaptureRecord[];
    selectedCaptureId: string | null;
    onSelectCapture: (captureId: string) => void;
    onDeleteCapture: (captureId: string) => void;
    onExport: (captureId: string, target: 'clipboard' | 'file') => void;
  } = $props();
</script>

<Sheet.Root bind:open>
  <Sheet.Content side="right" class="space-y-3">
    <Sheet.Header>
      <Sheet.Title>Recent Captures</Sheet.Title>
      <Sheet.Description>Browse, copy, and reopen your latest screenshots.</Sheet.Description>
    </Sheet.Header>

    <ScrollArea class="max-h-[70vh] space-y-2">
      {#if captures.length === 0}
        <p class="rounded-md border border-dashed border-border p-3 text-sm text-muted-foreground">
          No captures yet. Start with Area, Window, or Full Screen.
        </p>
      {/if}

      {#each captures as capture (capture.id)}
        <button
          type="button"
          class={[
            'mb-2 w-full rounded-lg border p-2 text-left transition-colors hover:bg-muted',
            selectedCaptureId === capture.id && 'border-accent bg-accent/10'
          ]}
          onclick={() => onSelectCapture(capture.id)}
        >
          <div class="flex items-center justify-between gap-2">
            <div class="flex items-center gap-2 text-xs text-muted-foreground">
              <ImageIcon size={14} />
              {new Date(capture.createdAt).toLocaleString()}
            </div>
            <div class="flex items-center gap-1">
              <Button size="icon" variant="ghost" onclick={(event: MouseEvent) => { event.stopPropagation(); onExport(capture.id, 'clipboard'); }}>
                <Copy size={14} />
              </Button>
              <Button size="icon" variant="ghost" onclick={(event: MouseEvent) => { event.stopPropagation(); onExport(capture.id, 'file'); }}>
                <FolderDown size={14} />
              </Button>
              <Button size="icon" variant="ghost" onclick={(event: MouseEvent) => { event.stopPropagation(); onDeleteCapture(capture.id); }}>
                <Trash2 size={14} />
              </Button>
            </div>
          </div>
          <p class="mt-1 truncate text-xs text-muted-foreground">{capture.filePath}</p>
        </button>
      {/each}
    </ScrollArea>
  </Sheet.Content>
</Sheet.Root>
