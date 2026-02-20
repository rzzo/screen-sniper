<svelte:options runes={true} />
<script lang="ts">
  import WandSparkles from 'lucide-svelte/icons/wand-sparkles';
  import FileText from 'lucide-svelte/icons/file-text';
  import Loader from 'lucide-svelte/icons/loader';

  import * as Dialog from '$comp/ui/dialog';
  import Button from '$comp/ui/button.svelte';
  import Textarea from '$comp/ui/textarea.svelte';
  import type { AIOptimizeMode } from '$lib/types/domain';

  let {
    open = $bindable(false),
    aiConfigured,
    defaultPrompt = '',
    onRun,
    output,
    loading = false
  }: {
    open?: boolean;
    aiConfigured: boolean;
    defaultPrompt?: string;
    onRun: (mode: AIOptimizeMode, prompt?: string) => void;
    output: string;
    loading?: boolean;
  } = $props();

  let prompt = $state('');

  $effect(() => {
    prompt = defaultPrompt;
  });
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="space-y-4">
    <Dialog.Header>
      <Dialog.Title>AI Helper</Dialog.Title>
      <Dialog.Description>
        Optimize prompts or extract text from the selected screenshot.
      </Dialog.Description>
    </Dialog.Header>

    {#if !aiConfigured}
      <p class="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-sm">
        Configure your OpenAI API key in Settings before using AI features.
      </p>
    {:else}
      <div class="grid gap-2">
        <label for="ai-prompt" class="text-xs font-semibold uppercase text-muted-foreground">
          Prompt optimizer
        </label>
        <Textarea
          id="ai-prompt"
          bind:value={prompt}
          placeholder="Paste your rough prompt here..."
          rows={5}
        />
        <div class="flex items-center gap-2">
          <Button onclick={() => onRun('prompt_optimize', prompt)} disabled={loading || prompt.trim().length === 0}>
            <WandSparkles size={15} />
            Optimize prompt
          </Button>
          <Button variant="secondary" onclick={() => onRun('image_to_text')} disabled={loading}>
            <FileText size={15} />
            Extract text from image
          </Button>
        </div>
      </div>
    {/if}

    <div class="rounded-md border border-border bg-background/70 p-3">
      <h4 class="mb-2 text-xs font-semibold uppercase text-muted-foreground">Output</h4>
      {#if loading}
        <div class="flex items-center gap-2 text-sm text-muted-foreground">
          <Loader class="animate-spin" size={14} />
          Generating...
        </div>
      {:else if output.length > 0}
        <pre class="whitespace-pre-wrap text-sm">{output}</pre>
      {:else}
        <p class="text-sm text-muted-foreground">No output yet.</p>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => (open = false)}>Close</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
