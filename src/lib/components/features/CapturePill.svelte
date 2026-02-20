<svelte:options runes={true} />
<script lang="ts">
  import CircleStop from 'lucide-svelte/icons/circle-stop';
  import MoveHorizontal from 'lucide-svelte/icons/move-horizontal';

  import Card from '$comp/ui/card.svelte';
  import Button from '$comp/ui/button.svelte';
  import Badge from '$comp/ui/badge.svelte';
  import { startWindowDrag } from '$lib/utils/window-drag';

  let {
    mode,
    onStop
  }: {
    mode: 'area' | 'window';
    onStop: () => void;
  } = $props();

  async function handlePillDragStart(event: MouseEvent): Promise<void> {
    await startWindowDrag(event);
  }
</script>

<Card
  class="flex h-full w-full cursor-grab items-center justify-between gap-2 rounded-full border-border/80 bg-card/95 px-3 py-2 shadow-sm active:cursor-grabbing"
  onmousedown={(event: MouseEvent) => void handlePillDragStart(event)}
>
  <div class="inline-flex min-w-0 flex-1 items-center gap-2 text-xs text-muted-foreground">
    <MoveHorizontal size={14} />
    <span class="font-medium">Drag to reposition</span>
    <Badge variant="secondary">{mode === 'area' ? 'Area select' : 'Window select'}</Badge>
  </div>

  <Button
    size="sm"
    variant="destructive"
    aria-label="Stop capture"
    data-no-drag
    onclick={onStop}
    onmousedown={(event: MouseEvent) => event.stopPropagation()}
    onpointerdown={(event: PointerEvent) => event.stopPropagation()}
  >
    <CircleStop size={14} />
    Stop Capture
  </Button>
</Card>
