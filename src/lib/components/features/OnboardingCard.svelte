<svelte:options runes={true} />
<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import Circle from 'lucide-svelte/icons/circle';
  import Shield from 'lucide-svelte/icons/shield';
  import Sparkles from 'lucide-svelte/icons/sparkles';
  import Camera from 'lucide-svelte/icons/camera';
  import Keyboard from 'lucide-svelte/icons/keyboard';

  import Card from '$comp/ui/card.svelte';
  import Badge from '$comp/ui/badge.svelte';
  import Button from '$comp/ui/button.svelte';
  import Separator from '$comp/ui/separator.svelte';

  let {
    visible,
    aiConfigured,
    hasCapture,
    screenRecordingGranted,
    captureBusy = false,
    onRequestScreenRecording,
    onOpenScreenRecording,
    onOpenAccessibility,
    onTryCapture,
    onOpenSettings,
    onComplete,
    onSkip
  }: {
    visible: boolean;
    aiConfigured: boolean;
    hasCapture: boolean;
    screenRecordingGranted: boolean;
    captureBusy?: boolean;
    onRequestScreenRecording: () => void;
    onOpenScreenRecording: () => void;
    onOpenAccessibility: () => void;
    onTryCapture: () => void;
    onOpenSettings: () => void;
    onComplete: () => void;
    onSkip: () => void;
  } = $props();

  const checklist = $derived([
    {
      id: 'screen',
      label: 'Grant Screen Recording',
      done: screenRecordingGranted,
      detail: 'Needed for area, window, and full-screen captures.'
    },
    {
      id: 'accessibility',
      label: 'Grant Accessibility',
      done: false,
      detail: 'Recommended for reliable global hotkeys and interactions.'
    },
    {
      id: 'capture',
      label: 'Take your first capture',
      done: hasCapture,
      detail: hasCapture ? 'Done' : 'Use Area capture once to unlock editing flow.'
    },
    {
      id: 'ai',
      label: 'Optional: connect OpenAI key',
      done: aiConfigured,
      detail: aiConfigured ? 'Done' : 'Add your key in Settings for AI optimize/OCR.'
    }
  ]);

  const completedCount = $derived(checklist.filter((item) => item.done).length);
</script>

{#if visible}
  <section class="pointer-events-none absolute inset-0 z-30 flex items-start justify-center p-6">
    <Card class="pointer-events-auto w-[min(940px,95vw)] border-accent/30 bg-card/98 p-5">
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div class="mb-2 flex items-center gap-2">
            <Badge class="bg-accent/15 text-accent">Getting Started</Badge>
            <span class="text-xs text-muted-foreground">{completedCount}/4 complete</span>
          </div>
          <h2 class="text-lg font-semibold tracking-tight">Set up Screen Sniper in under 2 minutes</h2>
          <p class="mt-1 text-sm text-muted-foreground">
            Start with permissions, take one test capture, then optionally connect AI.
          </p>
        </div>

        <div class="flex items-center gap-2">
          <Button variant="outline" size="sm" onclick={onSkip}>Skip for now</Button>
          <Button size="sm" onclick={onComplete}>Mark complete</Button>
        </div>
      </div>

      <Separator class="my-4" />

      <div class="grid gap-3 md:grid-cols-2">
        {#each checklist as item (item.id)}
          <div class="rounded-lg border border-border/80 bg-background/70 p-3">
            <div class="flex items-start gap-2">
              <div class="mt-0.5">
                {#if item.done}
                  <Check size={16} class="text-accent" />
                {:else}
                  <Circle size={16} class="text-muted-foreground" />
                {/if}
              </div>
              <div class="min-w-0 flex-1">
                <p class="text-sm font-medium">{item.label}</p>
                <p class="text-xs text-muted-foreground">{item.detail}</p>
              </div>
            </div>

            {#if item.id === 'screen'}
              <div class="mt-3 flex flex-wrap gap-2">
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={screenRecordingGranted}
                  onclick={onRequestScreenRecording}
                >
                  <Shield size={14} />
                  {screenRecordingGranted ? 'Granted' : 'Request access'}
                </Button>
                <Button size="sm" variant="outline" onclick={onOpenScreenRecording}>
                  Open Settings
                </Button>
              </div>
            {:else if item.id === 'accessibility'}
              <Button class="mt-3" size="sm" variant="secondary" onclick={onOpenAccessibility}>
                <Keyboard size={14} />
                Open Accessibility Settings
              </Button>
            {:else if item.id === 'capture'}
              <Button class="mt-3" size="sm" variant="secondary" disabled={captureBusy} onclick={onTryCapture}>
                <Camera size={14} />
                {captureBusy ? 'Capturing…' : 'Take first area capture'}
              </Button>
            {:else}
              <Button class="mt-3" size="sm" variant="secondary" onclick={onOpenSettings}>
                <Sparkles size={14} />
                Open Settings
              </Button>
            {/if}
          </div>
        {/each}
      </div>
    </Card>
  </section>
{/if}
