<svelte:options runes={true} />
<script lang="ts">
  import KeyRound from 'lucide-svelte/icons/key-round';
  import Save from 'lucide-svelte/icons/save';

  import * as Dialog from '$comp/ui/dialog';
  import * as Form from '$comp/ui/form';
  import Button from '$comp/ui/button.svelte';
  import Input from '$comp/ui/input.svelte';
  import Switch from '$comp/ui/switch.svelte';
  import type { AppSettings } from '$lib/types/domain';

  let {
    open = $bindable(false),
    settings,
    aiConfigured,
    onSaveSettings,
    onSaveOpenAiKey
  }: {
    open?: boolean;
    settings: AppSettings | null;
    aiConfigured: boolean;
    onSaveSettings: (patch: Partial<AppSettings>) => void;
    onSaveOpenAiKey: (key: string) => void;
  } = $props();

  let localSaveDir = $state('');
  let localFormat = $state<'png' | 'jpg'>('png');
  let localLaunch = $state(false);
  let localAiEnabled = $state(true);
  let localOpenToolbar = $state('CommandOrControl+Shift+Space');
  let localAreaCapture = $state('CommandOrControl+Shift+1');
  let localFullCapture = $state('CommandOrControl+Shift+2');
  let apiKey = $state('');

  $effect(() => {
    if (settings) {
      localSaveDir = settings.saveDir;
      localFormat = settings.fileFormat;
      localLaunch = settings.launchAtLogin;
      localAiEnabled = settings.aiEnabled;
      localOpenToolbar = settings.hotkeys.openToolbar;
      localAreaCapture = settings.hotkeys.areaCapture;
      localFullCapture = settings.hotkeys.fullCapture;
    }
  });

  function saveSettings(): void {
    onSaveSettings({
      saveDir: localSaveDir,
      fileFormat: localFormat,
      launchAtLogin: localLaunch,
      aiEnabled: localAiEnabled,
      hotkeys: {
        openToolbar: localOpenToolbar,
        areaCapture: localAreaCapture,
        fullCapture: localFullCapture
      }
    });
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="space-y-4">
    <Dialog.Header>
      <Dialog.Title>Settings</Dialog.Title>
      <Dialog.Description>Configure capture defaults, hotkeys, and OpenAI access.</Dialog.Description>
    </Dialog.Header>

    <div class="grid gap-4">
      <Form.Field>
        <Form.Label>Default save directory</Form.Label>
        <Input bind:value={localSaveDir} placeholder="/Users/you/Pictures/ScreenSniper" />
      </Form.Field>

      <div class="grid grid-cols-2 gap-3">
        <Form.Field>
          <Form.Label>Output format</Form.Label>
          <select
            class="h-10 rounded-md border border-border bg-background px-3 text-sm"
            bind:value={localFormat}
          >
            <option value="png">PNG</option>
            <option value="jpg">JPG</option>
          </select>
        </Form.Field>

        <Form.Field>
          <Form.Label>AI key status</Form.Label>
          <p class="rounded-md border border-border bg-background px-3 py-2 text-sm">
            {aiConfigured ? 'Configured' : 'Not configured'}
          </p>
        </Form.Field>
      </div>

      <div class="grid gap-2">
        <Form.Label>Hotkeys</Form.Label>
        <div class="grid grid-cols-3 gap-2">
          <Input bind:value={localOpenToolbar} placeholder="Open toolbar" />
          <Input bind:value={localAreaCapture} placeholder="Area capture" />
          <Input bind:value={localFullCapture} placeholder="Full capture" />
        </div>
      </div>

      <div class="grid grid-cols-2 gap-3 rounded-md border border-border p-3">
        <div class="flex items-center justify-between gap-2">
          <span class="text-sm">Launch at login</span>
          <Switch bind:checked={localLaunch} />
        </div>
        <div class="flex items-center justify-between gap-2">
          <span class="text-sm">Enable AI</span>
          <Switch bind:checked={localAiEnabled} />
        </div>
      </div>

      <div class="grid gap-2 rounded-md border border-border p-3">
        <Form.Label>OpenAI API key</Form.Label>
        <div class="flex items-center gap-2">
          <Input bind:value={apiKey} type="password" placeholder="sk-..." />
          <Button variant="secondary" onclick={() => onSaveOpenAiKey(apiKey)}>
            <KeyRound size={14} />
            Save key
          </Button>
        </div>
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
      <Button onclick={saveSettings}>
        <Save size={14} />
        Save settings
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
