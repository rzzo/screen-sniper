<svelte:options runes={true} />
<script lang="ts">
  import ArrowRight from 'lucide-svelte/icons/arrow-right';
  import Type from 'lucide-svelte/icons/type';
  import Square from 'lucide-svelte/icons/square';
  import Blinds from 'lucide-svelte/icons/blinds';
  import Undo2 from 'lucide-svelte/icons/undo-2';
  import Redo2 from 'lucide-svelte/icons/redo-2';
  import Save from 'lucide-svelte/icons/save';
  import Eraser from 'lucide-svelte/icons/eraser';
  import Copy from 'lucide-svelte/icons/copy';
  import Download from 'lucide-svelte/icons/download';
  import Share2 from 'lucide-svelte/icons/share-2';

  import Button from '$comp/ui/button.svelte';
  import Toggle from '$comp/ui/toggle.svelte';
  import Slider from '$comp/ui/slider.svelte';
  import { capturePreview } from '$lib/services/desktop-api';
  import type { AnnotationDoc, AnnotationItem, CaptureRecord } from '$lib/types/domain';
  import {
    annotationReducer,
    createInitialAnnotationState,
    type AnnotationState
  } from '$lib/utils/annotation-reducer';

  type Tool = AnnotationItem['kind'];

  let {
    capture,
    onSave,
    onExport
  }: {
    capture: CaptureRecord | null;
    onSave: (captureId: string, doc: AnnotationDoc) => void;
    onExport: (captureId: string, target: 'clipboard' | 'file' | 'share') => void;
  } = $props();

  let tool = $state<Tool>('rect');
  let color: string = $state('#E85D32');
  let thickness: number = $state(3);
  let blurStrength: number = $state(16);
  let annotationState: AnnotationState = $state(createInitialAnnotationState(1400, 900));
  let drawing: { x: number; y: number } | null = $state(null);
  let previewSrc = $state('');
  let previewLoading = $state(false);
  let previewError = $state('');

  $effect(() => {
    if (!capture) {
      annotationState = createInitialAnnotationState(1400, 900);
      return;
    }

    if (capture.annotation) {
      annotationState = {
        past: [],
        present: capture.annotation,
        future: []
      };
    } else {
      annotationState = createInitialAnnotationState(capture.width, capture.height);
    }
  });

  $effect(() => {
    if (!capture) {
      previewSrc = '';
      previewError = '';
      previewLoading = false;
      return;
    }

    const captureId = capture.id;
    previewLoading = true;
    previewError = '';

    void (async () => {
      try {
        const src = await capturePreview(captureId);
        if (capture && capture.id === captureId) {
          previewSrc = src;
        }
      } catch (error) {
        previewError = error instanceof Error ? error.message : 'Failed to load image preview';
      } finally {
        if (capture && capture.id === captureId) {
          previewLoading = false;
        }
      }
    })();
  });

  const selectedToolLabel = $derived(
    tool === 'text'
      ? 'Text'
      : tool === 'arrow'
        ? 'Arrow'
        : tool === 'rect'
          ? 'Rectangle'
          : 'Blur'
  );

  function dispatch(action: Parameters<typeof annotationReducer>[1]): void {
    annotationState = annotationReducer(annotationState, action);
  }

  function toRelative(event: PointerEvent): { x: number; y: number } {
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    return {
      x: event.clientX - rect.left,
      y: event.clientY - rect.top
    };
  }

  function startDraw(event: PointerEvent): void {
    if (!capture) {
      return;
    }

    const point = toRelative(event);

    if (tool === 'text') {
      dispatch({
        type: 'add',
        item: {
          id: crypto.randomUUID(),
          kind: 'text',
          x: point.x,
          y: point.y,
          text: 'Text',
          color,
          fontSize: 24
        }
      });
      return;
    }

    drawing = point;
  }

  function endDraw(event: PointerEvent): void {
    if (!capture || !drawing) {
      return;
    }

    const point = toRelative(event);
    const x = Math.min(drawing.x, point.x);
    const y = Math.min(drawing.y, point.y);
    const width = Math.abs(point.x - drawing.x);
    const height = Math.abs(point.y - drawing.y);

    if (width < 2 || height < 2) {
      drawing = null;
      return;
    }

    if (tool === 'rect') {
      dispatch({
        type: 'add',
        item: {
          id: crypto.randomUUID(),
          kind: 'rect',
          x,
          y,
          width,
          height,
          color,
          strokeWidth: thickness
        }
      });
    } else if (tool === 'blur') {
      dispatch({
        type: 'add',
        item: {
          id: crypto.randomUUID(),
          kind: 'blur',
          x,
          y,
          width,
          height,
          strength: blurStrength
        }
      });
    } else {
      dispatch({
        type: 'add',
        item: {
          id: crypto.randomUUID(),
          kind: 'arrow',
          x: drawing.x,
          y: drawing.y,
          x2: point.x,
          y2: point.y,
          color,
          strokeWidth: thickness
        }
      });
    }

    drawing = null;
  }

  function save(): void {
    if (capture) {
      onSave(capture.id, annotationState.present);
    }
  }

  function editText(item: AnnotationItem): void {
    if (item.kind !== 'text') {
      return;
    }

    const result = window.prompt('Edit text', item.text);
    if (result === null) {
      return;
    }

    dispatch({
      type: 'update',
      item: {
        ...item,
        text: result
      }
    });
  }
</script>

<div class="grid gap-3">
  <div class="flex flex-wrap items-center gap-2 rounded-lg border border-border/80 bg-card/90 p-2">
    <Toggle pressed={tool === 'text'} onclick={() => (tool = 'text')}>
      <Type size={14} />
      Text
    </Toggle>
    <Toggle pressed={tool === 'arrow'} onclick={() => (tool = 'arrow')}>
      <ArrowRight size={14} />
      Arrow
    </Toggle>
    <Toggle pressed={tool === 'rect'} onclick={() => (tool = 'rect')}>
      <Square size={14} />
      Rectangle
    </Toggle>
    <Toggle pressed={tool === 'blur'} onclick={() => (tool = 'blur')}>
      <Blinds size={14} />
      Blur
    </Toggle>

    <input type="color" bind:value={color} class="h-9 w-10 cursor-pointer rounded-md border border-border bg-transparent" />

    <div class="flex min-w-44 items-center gap-2">
      <span class="text-xs text-muted-foreground">Thickness</span>
      <Slider bind:value={thickness} min={1} max={12} step={1} />
    </div>

    <div class="ml-auto flex items-center gap-1">
      <Button size="icon" variant="ghost" onclick={() => dispatch({ type: 'undo' })}>
        <Undo2 size={14} />
      </Button>
      <Button size="icon" variant="ghost" onclick={() => dispatch({ type: 'redo' })}>
        <Redo2 size={14} />
      </Button>
      <Button size="icon" variant="ghost" onclick={() => dispatch({ type: 'clear' })}>
        <Eraser size={14} />
      </Button>
      <Button variant="secondary" onclick={save} disabled={!capture}>
        <Save size={14} />
        Save
      </Button>
      <Button size="icon" variant="ghost" onclick={() => capture && onExport(capture.id, 'clipboard')} disabled={!capture}>
        <Copy size={14} />
      </Button>
      <Button size="icon" variant="ghost" onclick={() => capture && onExport(capture.id, 'file')} disabled={!capture}>
        <Download size={14} />
      </Button>
      <Button size="icon" variant="ghost" onclick={() => capture && onExport(capture.id, 'share')} disabled={!capture}>
        <Share2 size={14} />
      </Button>
    </div>
  </div>

  {#if capture}
    <div class="relative overflow-auto rounded-xl border border-border/80 bg-black/80 p-2">
      <div class="relative mx-auto w-fit" role="application" onpointerdown={startDraw} onpointerup={endDraw}>
        {#if previewLoading}
          <div class="flex h-[40vh] min-w-[40vw] items-center justify-center rounded-md bg-black/70 text-sm text-white/70">
            Loading preview…
          </div>
        {:else if previewError}
          <div class="flex h-[40vh] min-w-[40vw] items-center justify-center rounded-md bg-black/70 px-4 text-center text-sm text-red-200">
            {previewError}
          </div>
        {:else}
          <img
            src={previewSrc}
            alt="Capture"
            class="max-h-[62vh] rounded-md"
            draggable="false"
          />
        {/if}

        <svg class="pointer-events-none absolute inset-0 h-full w-full">
          {#each annotationState.present.items as item (item.id)}
            {#if item.kind === 'arrow'}
              <defs>
                <marker id={`arrow-${item.id}`} markerWidth="10" markerHeight="7" refX="10" refY="3.5" orient="auto">
                  <polygon points="0 0, 10 3.5, 0 7" fill={item.color}></polygon>
                </marker>
              </defs>
              <line
                x1={item.x}
                y1={item.y}
                x2={item.x2}
                y2={item.y2}
                stroke={item.color}
                stroke-width={item.strokeWidth}
                marker-end={`url(#arrow-${item.id})`}
              ></line>
            {:else if item.kind === 'rect'}
              <rect
                x={item.x}
                y={item.y}
                width={item.width}
                height={item.height}
                fill="transparent"
                stroke={item.color}
                stroke-width={item.strokeWidth}
              ></rect>
            {/if}
          {/each}
        </svg>

        {#each annotationState.present.items as item (item.id)}
          {#if item.kind === 'text'}
            <button
              type="button"
              class="absolute bg-transparent px-1 text-left"
              style={`left:${item.x}px;top:${item.y}px;color:${item.color};font-size:${item.fontSize}px;`}
              onclick={() => editText(item)}
            >
              {item.text}
            </button>
          {:else if item.kind === 'blur'}
            <div
              class="pointer-events-none absolute border border-white/30 bg-white/25 backdrop-blur-[8px]"
              style={`left:${item.x}px;top:${item.y}px;width:${item.width}px;height:${item.height}px;`}
            ></div>
          {/if}
        {/each}
      </div>
    </div>
  {:else}
    <div class="rounded-xl border border-dashed border-border p-10 text-center text-muted-foreground">
      Select or create a capture to start annotating. Current tool: <strong>{selectedToolLabel}</strong>
    </div>
  {/if}
</div>
