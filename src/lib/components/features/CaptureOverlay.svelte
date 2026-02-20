<svelte:options runes={true} />
<script lang="ts">
  import { onMount } from 'svelte';
  import Crosshair from 'lucide-svelte/icons/crosshair';
  import AppWindow from 'lucide-svelte/icons/app-window';
  import Keyboard from 'lucide-svelte/icons/keyboard';

  import Badge from '$comp/ui/badge.svelte';
  import Button from '$comp/ui/button.svelte';
  import { cursorPosition, getCurrentWindow } from '@tauri-apps/api/window';
  import {
    captureSessionCommitArea,
    captureSessionCommitWindow,
    captureSessionCancel,
    captureWindows
  } from '$lib/services/desktop-api';
  import type { CaptureResult, WindowCandidate } from '$lib/types/domain';
  import { emitTo } from '@tauri-apps/api/event';

  type Point = { x: number; y: number };

  let {
    sessionId,
    mode,
    displayId
  }: {
    sessionId: string;
    mode: 'area' | 'window';
    displayId: number;
  } = $props();

  let dragStart = $state<Point | null>(null);
  let dragCurrent = $state<Point | null>(null);
  let pointer = $state<Point | null>(null);
  let busy = $state(false);
  let committing = $state(false);

  let windows = $state<WindowCandidate[]>([]);
  let hoveredWindowId = $state<number | null>(null);

  const hasDragSelection = $derived(Boolean(dragStart && dragCurrent));

  const selection = $derived.by(() => {
    if (!dragStart || !dragCurrent) {
      return null;
    }

    const x = Math.min(dragStart.x, dragCurrent.x);
    const y = Math.min(dragStart.y, dragCurrent.y);
    const width = Math.abs(dragCurrent.x - dragStart.x);
    const height = Math.abs(dragCurrent.y - dragStart.y);

    return { x, y, width, height };
  });

  const displayWindows = $derived.by(() => {
    const filtered: WindowCandidate[] = windows.filter(
      (windowCandidate: WindowCandidate) => windowCandidate.displayId === displayId
    );

    return [...filtered].sort((a: WindowCandidate, b: WindowCandidate) => {
        if (a.layer !== b.layer) {
          return a.layer - b.layer;
        }

        const areaA = a.width * a.height;
        const areaB = b.width * b.height;
        return areaA - areaB;
      });
  });

  const hoveredWindow = $derived(
    hoveredWindowId
      ? displayWindows.find((windowCandidate: WindowCandidate) => windowCandidate.id === hoveredWindowId) ?? null
      : null
  );

  async function emitResult(payload: { result?: CaptureResult; error?: string }): Promise<void> {
    await emitTo('main', 'capture-session-result', {
      sessionId,
      ...payload
    });
  }

  async function cancelCapture(): Promise<void> {
    if (busy) {
      return;
    }

    await captureSessionCancel(sessionId);
  }

  async function runAreaCapture(): Promise<void> {
    const commitSelection = selection ? { ...selection } : null;
    if (!commitSelection || busy) {
      return;
    }

    if (commitSelection.width < 4 || commitSelection.height < 4) {
      return;
    }

    busy = true;
    committing = true;
    dragStart = null;
    dragCurrent = null;
    hoveredWindowId = null;
    await waitForRenderFrames(2);

    try {
      const result = await captureSessionCommitArea(sessionId, displayId, commitSelection);
      await emitResult({ result });
    } catch (error) {
      busy = false;
      committing = false;
      await emitResult({ error: error instanceof Error ? error.message : 'Area capture failed' });
    }
  }

  async function runWindowCapture(windowId: number): Promise<void> {
    if (busy) {
      return;
    }

    busy = true;
    committing = true;
    hoveredWindowId = null;
    await waitForRenderFrames(2);

    try {
      const result = await captureSessionCommitWindow(sessionId, windowId);
      await emitResult({ result });
    } catch (error) {
      busy = false;
      committing = false;
      await emitResult({ error: error instanceof Error ? error.message : 'Window capture failed' });
    }
  }

  async function waitForRenderFrames(frameCount: number): Promise<void> {
    for (let index = 0; index < frameCount; index += 1) {
      await new Promise<void>((resolve) => {
        requestAnimationFrame(() => resolve());
      });
    }
  }

  function updateHoveredWindow(point: Point): void {
    const hit = displayWindows.find((candidate: WindowCandidate) => {
      return (
        point.x >= candidate.x &&
        point.x <= candidate.x + candidate.width &&
        point.y >= candidate.y &&
        point.y <= candidate.y + candidate.height
      );
    });

    hoveredWindowId = hit?.id ?? null;
  }

  function handlePointerDown(event: PointerEvent): void {
    pointer = { x: event.clientX, y: event.clientY };

    if (mode !== 'area' || busy || event.button !== 0) {
      return;
    }

    dragStart = { x: event.clientX, y: event.clientY };
    dragCurrent = { x: event.clientX, y: event.clientY };
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function handlePointerMove(event: PointerEvent): void {
    pointer = { x: event.clientX, y: event.clientY };

    if (mode === 'window') {
      if (!committing) {
        updateHoveredWindow({ x: event.clientX, y: event.clientY });
      }
      return;
    }

    if (!dragStart || busy) {
      return;
    }

    dragCurrent = { x: event.clientX, y: event.clientY };
  }

  function handlePointerUp(event: PointerEvent): void {
    pointer = { x: event.clientX, y: event.clientY };

    if (mode !== 'area' || !dragStart || busy) {
      return;
    }

    dragCurrent = { x: event.clientX, y: event.clientY };
    void runAreaCapture();
  }

  function handlePointerEnter(event: PointerEvent): void {
    pointer = { x: event.clientX, y: event.clientY };
  }

  function handlePointerLeave(): void {
    pointer = null;
  }

  async function syncPointerFromCursor(): Promise<void> {
    try {
      const appWindow = getCurrentWindow();
      const [globalPosition, origin] = await Promise.all([cursorPosition(), appWindow.outerPosition()]);
      const localX = globalPosition.x - origin.x;
      const localY = globalPosition.y - origin.y;

      if (localX < 0 || localX > window.innerWidth || localY < 0 || localY > window.innerHeight) {
        pointer = null;
        return;
      }

      pointer = { x: localX, y: localY };
    } catch {
      pointer = null;
    }
  }

  onMount(() => {
    let disposed = false;
    const appWindow = getCurrentWindow();
    let cursorSyncTimer: ReturnType<typeof setInterval> | undefined;

    async function boot(): Promise<void> {
      if (mode === 'window') {
        const candidates = await captureWindows();
        if (!disposed) {
          windows = candidates;
        }
      }
    }

    function onKeyDown(event: KeyboardEvent): void {
      if (event.key === 'Escape' || (event.key === '.' && (event.metaKey || event.ctrlKey))) {
        event.preventDefault();
        void cancelCapture();
      }
    }

    window.addEventListener('keydown', onKeyDown);
    void appWindow.setCursorVisible(false);
    void syncPointerFromCursor();
    cursorSyncTimer = setInterval(() => {
      if (disposed || committing) {
        return;
      }
      void syncPointerFromCursor();
    }, 16);
    void boot();

    return () => {
      disposed = true;
      clearInterval(cursorSyncTimer);
      void appWindow.setCursorVisible(true);
      window.removeEventListener('keydown', onKeyDown);
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="relative h-screen w-screen cursor-none select-none overflow-hidden bg-black/24"
  onpointerdown={handlePointerDown}
  onpointerenter={handlePointerEnter}
  onpointerleave={handlePointerLeave}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
>
  {#if !committing}
    <div class="absolute left-4 top-4 z-30 flex cursor-none items-center gap-2 rounded-full border border-border/70 bg-background/95 px-3 py-2 text-xs shadow-sm">
      {#if mode === 'area'}
        <Crosshair size={14} />
        <span>Drag to select area</span>
      {:else}
        <AppWindow size={14} />
        <span>Hover and click a window</span>
      {/if}

      <Badge variant="secondary">ESC or Cmd+.</Badge>
      <Button size="sm" variant="outline" class="cursor-none" onclick={() => void cancelCapture()}>Cancel</Button>
    </div>
  {/if}

  {#if mode === 'window' && !committing}
    {#each displayWindows as candidate, index (candidate.id)}
      <button
        class={[
          'absolute cursor-none rounded-lg border border-white/18 bg-black/8 transition-colors',
          hoveredWindowId === candidate.id && 'border-accent bg-accent/30 shadow-[0_0_0_1px_hsl(var(--accent))]'
        ]}
        style={`left:${candidate.x}px;top:${candidate.y}px;width:${candidate.width}px;height:${candidate.height}px;z-index:${1000 - index};`}
        onclick={() => void runWindowCapture(candidate.id)}
        aria-label={`Capture window ${candidate.title}`}
      ></button>
    {/each}

    {#if hoveredWindow}
      <div
        class="pointer-events-none absolute z-[1200] rounded-md border border-accent bg-background/90 px-2 py-1 text-[11px]"
        style={`left:${Math.max(8, hoveredWindow.x)}px;top:${Math.max(8, hoveredWindow.y - 24)}px;`}
      >
        {hoveredWindow.title}
      </div>
    {/if}
  {/if}

  {#if mode === 'area' && !committing && hasDragSelection && selection}
    <div
      class="pointer-events-none absolute z-10 rounded-sm border border-accent bg-accent/20"
      style={`left:${selection.x}px;top:${selection.y}px;width:${selection.width}px;height:${selection.height}px;`}
    ></div>
  {/if}

  {#if !committing}
    <div class="pointer-events-none absolute bottom-4 left-4 inline-flex cursor-none items-center gap-1 rounded-full bg-background/90 px-2 py-1 text-[11px] text-muted-foreground">
      <Keyboard size={12} />
      Single-click capture, no double click required
    </div>
  {/if}

  {#if pointer && !committing}
    <div
      class="pointer-events-none absolute z-[1400] -translate-x-1/2 -translate-y-1/2"
      style={`left:${pointer.x}px;top:${pointer.y}px;`}
    >
      <div class="relative h-7 w-7 rounded-full border border-white/95 shadow-[0_0_0_1px_hsl(var(--accent)/0.9),0_0_14px_hsl(var(--accent)/0.25)]">
        <div class="absolute left-1/2 top-1/2 h-1 w-1 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white"></div>
        <div class="absolute left-1/2 top-0 h-[6px] w-px -translate-x-1/2 -translate-y-[3px] bg-white"></div>
        <div class="absolute bottom-0 left-1/2 h-[6px] w-px -translate-x-1/2 translate-y-[3px] bg-white"></div>
        <div class="absolute left-0 top-1/2 h-px w-[6px] -translate-x-[3px] -translate-y-1/2 bg-white"></div>
        <div class="absolute right-0 top-1/2 h-px w-[6px] translate-x-[3px] -translate-y-1/2 bg-white"></div>
      </div>
    </div>
  {/if}
</div>
