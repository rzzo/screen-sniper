<svelte:options runes={true} />
<script lang="ts">
  import Play from 'lucide-svelte/icons/play';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import Plus from 'lucide-svelte/icons/plus';

  import * as Popover from '$comp/ui/popover';
  import Button from '$comp/ui/button.svelte';
  import Input from '$comp/ui/input.svelte';
  import Textarea from '$comp/ui/textarea.svelte';
  import type { Action } from '$lib/types/domain';

  let {
    actions,
    selectedCaptureId,
    onRun,
    onCreate,
    onDelete
  }: {
    actions: Action[];
    selectedCaptureId: string | null;
    onRun: (actionId: string, captureId: string) => void;
    onCreate: (name: string, template: string) => void;
    onDelete: (actionId: string) => void;
  } = $props();

  let actionName = $state('');
  let actionTemplate = $state('Summarize this screenshot and suggest next actions: {{image_path}}');
</script>

<Popover.Root>
  <Popover.Trigger>
    {#snippet child(ctx: { props: Record<string, unknown> })}
      <Button {...ctx.props} variant="outline" size="sm">
        Custom Actions
      </Button>
    {/snippet}
  </Popover.Trigger>

  <Popover.Content class="w-[360px] space-y-3">
    <div class="space-y-2">
      <h4 class="text-sm font-semibold">Quick actions</h4>
      {#if actions.length === 0}
        <p class="text-xs text-muted-foreground">No custom actions yet.</p>
      {:else}
        <div class="space-y-1">
          {#each actions as action (action.id)}
            <div class="flex items-center justify-between gap-2 rounded-md border border-border p-2">
              <p class="truncate text-xs font-medium">{action.name}</p>
              <div class="flex items-center gap-1">
                <Button
                  size="icon"
                  variant="ghost"
                  disabled={!selectedCaptureId}
                  onclick={() => selectedCaptureId && onRun(action.id, selectedCaptureId)}
                >
                  <Play size={14} />
                </Button>
                <Button size="icon" variant="ghost" onclick={() => onDelete(action.id)}>
                  <Trash2 size={14} />
                </Button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="space-y-2 rounded-md border border-border p-2">
      <h5 class="text-xs font-semibold uppercase text-muted-foreground">Create action</h5>
      <Input bind:value={actionName} placeholder="Action name" />
      <Textarea bind:value={actionTemplate} rows={3} />
      <Button
        variant="secondary"
        class="w-full"
        onclick={() => {
          if (actionName.trim().length > 0) {
            onCreate(actionName, actionTemplate);
            actionName = '';
          }
        }}
      >
        <Plus size={14} />
        Add action
      </Button>
    </div>
  </Popover.Content>
</Popover.Root>
