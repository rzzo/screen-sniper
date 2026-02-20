<svelte:options runes={true} />
<script lang="ts">
  import Camera from 'lucide-svelte/icons/camera';
  import ScanLine from 'lucide-svelte/icons/scan-line';
  import AppWindow from 'lucide-svelte/icons/app-window';
  import RectangleHorizontal from 'lucide-svelte/icons/rectangle-horizontal';
  import History from 'lucide-svelte/icons/history';
  import Sparkles from 'lucide-svelte/icons/sparkles';
  import Settings2 from 'lucide-svelte/icons/settings-2';
  import Plus from 'lucide-svelte/icons/plus';
  import Ellipsis from 'lucide-svelte/icons/ellipsis';

  import Button from '$comp/ui/button.svelte';
  import * as Tooltip from '$comp/ui/tooltip';
  import * as DropdownMenu from '$comp/ui/dropdown-menu';
  import type { CaptureMode } from '$lib/types/domain';

  let {
    busy = false,
    onCapture,
    onOpenHistory,
    onOpenAi,
    onOpenSettings,
    onCreateAction,
    compact = false
  }: {
    busy?: boolean;
    compact?: boolean;
    onCapture: (mode: CaptureMode) => void;
    onOpenHistory: () => void;
    onOpenAi: () => void;
    onOpenSettings: () => void;
    onCreateAction: () => void;
  } = $props();

  const captureModes: { mode: CaptureMode; label: string; icon: typeof Camera }[] = [
    { mode: 'area', label: 'Capture area', icon: ScanLine },
    { mode: 'window', label: 'Capture window', icon: AppWindow },
    { mode: 'fullscreen', label: 'Capture full screen', icon: RectangleHorizontal }
  ];
</script>

<div class={['flex items-center gap-2', compact && 'gap-1']}>
  {#each captureModes as item}
    <Tooltip.Root>
      <Tooltip.Trigger>
        {#snippet child(ctx: { props: Record<string, unknown> })}
          <Button
            {...ctx.props}
            size="icon"
            variant="secondary"
            disabled={busy}
            onclick={() => onCapture(item.mode)}
            aria-label={item.label}
          >
            <item.icon size={16} />
          </Button>
        {/snippet}
      </Tooltip.Trigger>
      <Tooltip.Content>{item.label}</Tooltip.Content>
    </Tooltip.Root>
  {/each}

  <Button size="icon" variant="ghost" onclick={onOpenHistory} aria-label="Open history">
    <History size={16} />
  </Button>
  <Button size="icon" variant="ghost" onclick={onOpenAi} aria-label="Open AI helper">
    <Sparkles size={16} />
  </Button>

  <DropdownMenu.Root>
    <DropdownMenu.Trigger>
      {#snippet child(ctx: { props: Record<string, unknown> })}
        <Button {...ctx.props} size="icon" variant="ghost" aria-label="More">
          <Ellipsis size={16} />
        </Button>
      {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Content align="end">
      <DropdownMenu.Label>Actions</DropdownMenu.Label>
      <DropdownMenu.Item onclick={onCreateAction}>
        <Plus size={14} />
        New custom action
      </DropdownMenu.Item>
      <DropdownMenu.Separator />
      <DropdownMenu.Item onclick={onOpenSettings}>
        <Settings2 size={14} />
        Settings
      </DropdownMenu.Item>
    </DropdownMenu.Content>
  </DropdownMenu.Root>

  <div class="ml-1 inline-flex items-center gap-2 text-[11px] text-muted-foreground">
    <Camera size={13} />
    {#if busy}
      Capturing…
    {:else}
      Ready
    {/if}
  </div>
</div>
