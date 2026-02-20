<svelte:options runes={true} />
<script lang="ts">
  import { onMount } from 'svelte';
  import Sparkles from 'lucide-svelte/icons/sparkles';
  import Loader from 'lucide-svelte/icons/loader';
  import AppWindowMac from 'lucide-svelte/icons/app-window-mac';

  import { listen } from '@tauri-apps/api/event';
  import { availableMonitors, getCurrentWindow, PhysicalPosition } from '@tauri-apps/api/window';

  import Card from '$comp/ui/card.svelte';
  import Badge from '$comp/ui/badge.svelte';
  import Separator from '$comp/ui/separator.svelte';
  import Button from '$comp/ui/button.svelte';
  import Toolbar from '$comp/features/Toolbar.svelte';
  import CapturePill from '$comp/features/CapturePill.svelte';
  import CaptureOverlay from '$comp/features/CaptureOverlay.svelte';
  import AnnotationEditor from '$comp/features/AnnotationEditor.svelte';
  import HistorySheet from '$comp/features/HistorySheet.svelte';
  import AiPanel from '$comp/features/AiPanel.svelte';
  import SettingsDialog from '$comp/features/SettingsDialog.svelte';
  import ActionsPopover from '$comp/features/ActionsPopover.svelte';
  import OnboardingCard from '$comp/features/OnboardingCard.svelte';
  import {
    actionRun,
    aiOptimize,
    captureDelete,
    captureExport,
    captureList,
    captureNativeFullscreen,
    capturePermissionRequest,
    capturePermissionStatus,
    captureSessionCancel,
    captureSessionStart,
    captureUpdateAnnotations,
    listActions,
    openAiKeySet,
    openAiKeyStatus,
    openSystemPreferences,
    settingsGet,
    settingsSet,
    upsertAction,
    deleteAction
  } from '$lib/services/desktop-api';
  import { startWindowDrag } from '$lib/utils/window-drag';
  import type {
    Action,
    AIOptimizeMode,
    AnnotationDoc,
    AppSettings,
    CaptureMode,
    CaptureRecord,
    CaptureResult
  } from '$lib/types/domain';

  type CaptureSessionState =
    | { status: 'idle' }
    | { status: 'selecting'; sessionId: string; mode: 'area' | 'window' };

  type CaptureSessionResultPayload = {
    sessionId: string;
    result?: CaptureResult;
    error?: string;
  };

  type CaptureSessionStartedPayload = {
    sessionId: string;
    mode: 'area' | 'window';
  };

  type OverlayContext = {
    sessionId: string;
    mode: 'area' | 'window';
    displayId: number;
  };

  const overlayContext = readOverlayContext();

  let captures = $state<CaptureRecord[]>([]);
  let selectedCaptureId = $state<string | null>(null);
  let settings = $state<AppSettings | null>(null);
  let actions = $state<Action[]>([]);

  let captureSession = $state<CaptureSessionState>({ status: 'idle' });
  let busyCapture = $state(false);
  let loadingAi = $state(false);
  let aiConfigured = $state(false);
  let aiOutput = $state('');
  let status = $state('Booting…');
  let errorMessage = $state('');
  let screenRecordingGranted = $state(false);

  let openHistorySheet = $state(false);
  let openAiDialog = $state(false);
  let openSettingsDialog = $state(false);
  let suspendPositionPersist = $state(false);
  let dragPersistArmed = $state(false);

  let positionPersistTimer: ReturnType<typeof setTimeout> | undefined;
  let dragPersistDisarmTimer: ReturnType<typeof setTimeout> | undefined;

  const selectedCapture = $derived(
    captures.find((capture) => capture.id === selectedCaptureId) ?? captures[0] ?? null
  );
  const hasCapture = $derived(captures.length > 0);
  const showOnboarding = $derived(Boolean(settings && !settings.onboardingCompleted));
  const selectingCapture = $derived(captureSession.status === 'selecting');

  function readOverlayContext(): OverlayContext | null {
    if (typeof window === 'undefined') {
      return null;
    }

    const params = new URLSearchParams(window.location.search);
    if (params.get('overlay') !== '1') {
      return null;
    }

    const sessionId = params.get('sessionId');
    const mode = params.get('mode');
    const displayIdText = params.get('displayId');

    if (!sessionId || (mode !== 'area' && mode !== 'window') || !displayIdText) {
      return null;
    }

    const displayId = Number(displayIdText);
    if (!Number.isFinite(displayId)) {
      return null;
    }

    return {
      sessionId,
      mode,
      displayId
    };
  }

  async function refreshCaptures(): Promise<void> {
    const page = await captureList(50);
    captures = page.items;
    if (!selectedCaptureId && captures.length > 0) {
      selectedCaptureId = captures[0].id;
    }
  }

  async function refreshPermissions(): Promise<void> {
    const permission = await capturePermissionStatus();
    screenRecordingGranted = permission.screenRecording === 'granted';
  }

  async function clampPosition(x: number, y: number): Promise<{ x: number; y: number }> {
    const appWindow = getCurrentWindow();
    const monitors = await availableMonitors();
    if (monitors.length === 0) {
      return { x, y };
    }

    const size = await appWindow.outerSize();
    const visibleInset = 72;

    const monitor =
      monitors.find((candidate) => {
        const left = candidate.position.x - size.width + visibleInset;
        const right = candidate.position.x + candidate.size.width - visibleInset;
        const top = candidate.position.y - size.height + visibleInset;
        const bottom = candidate.position.y + candidate.size.height - visibleInset;

        return x >= left && x <= right && y >= top && y <= bottom;
      }) ?? monitors[0];

    const minX = monitor.position.x - size.width + visibleInset;
    const maxX = monitor.position.x + monitor.size.width - visibleInset;
    const minY = monitor.position.y - size.height + visibleInset;
    const maxY = monitor.position.y + monitor.size.height - visibleInset;

    return {
      x: Math.max(minX, Math.min(maxX, x)),
      y: Math.max(minY, Math.min(maxY, y))
    };
  }

  async function monitorIndexForPoint(x: number, y: number): Promise<number | undefined> {
    const monitors = await availableMonitors();
    const index = monitors.findIndex((candidate) => {
      return (
        x >= candidate.position.x &&
        x <= candidate.position.x + candidate.size.width &&
        y >= candidate.position.y &&
        y <= candidate.position.y + candidate.size.height
      );
    });

    if (index < 0) {
      return undefined;
    }

    return index;
  }

  async function restoreToolbarPosition(currentSettings: AppSettings): Promise<void> {
    const saved = currentSettings.toolbarPosition;
    if (!saved || selectingCapture) {
      return;
    }

    const appWindow = getCurrentWindow();
    const clamped = await clampPosition(saved.x, saved.y);
    await appWindow.setPosition(new PhysicalPosition(clamped.x, clamped.y));
  }

  function schedulePositionPersist(x: number, y: number): void {
    if (!settings || selectingCapture || suspendPositionPersist) {
      return;
    }

    clearTimeout(positionPersistTimer);
    positionPersistTimer = setTimeout(async () => {
      try {
        const appWindow = getCurrentWindow();
        const size = await appWindow.outerSize();
        if (size.width <= 380 && size.height <= 120) {
          return;
        }

        const clamped = await clampPosition(x, y);

        if (clamped.x !== x || clamped.y !== y) {
          await appWindow.setPosition(new PhysicalPosition(clamped.x, clamped.y));
        }

        const monitorIndex = await monitorIndexForPoint(clamped.x, clamped.y);
        settings = await settingsSet({
          toolbarPosition: clamped,
          lastMonitorId: monitorIndex
        });
      } catch (error) {
        errorMessage = error instanceof Error ? error.message : 'Failed to persist toolbar position';
      }
    }, 220);
  }

  function armDragPersist(): void {
    dragPersistArmed = true;
    clearTimeout(dragPersistDisarmTimer);
  }

  function touchDragPersist(): void {
    clearTimeout(dragPersistDisarmTimer);
    dragPersistDisarmTimer = setTimeout(() => {
      dragPersistArmed = false;
    }, 280);
  }

  async function handleMainWindowDragStart(event: MouseEvent): Promise<void> {
    const started = await startWindowDrag(event, {
      disabled: selectingCapture || suspendPositionPersist
    });

    if (started) {
      armDragPersist();
    }
  }

  async function boot(): Promise<void> {
    status = 'Loading local data…';
    errorMessage = '';

    try {
      const [settingsValue, aiStatus, actionsValue] = await Promise.all([
        settingsGet(),
        openAiKeyStatus(),
        listActions()
      ]);

      settings = settingsValue;
      aiConfigured = aiStatus.configured;
      actions = actionsValue;

      await Promise.all([refreshCaptures(), refreshPermissions(), restoreToolbarPosition(settingsValue)]);
      status = 'Ready';
    } catch (error) {
      status = 'Error';
      errorMessage = error instanceof Error ? error.message : 'Failed to load app state';
    }
  }

  async function handleCapture(mode: CaptureMode): Promise<void> {
    errorMessage = '';

    if (mode === 'fullscreen') {
      busyCapture = true;

      try {
        status = 'Capturing fullscreen…';
        const result = await captureNativeFullscreen();
        await refreshCaptures();
        selectedCaptureId = result.id;
        status = 'Capture complete';
      } catch (error) {
        errorMessage = error instanceof Error ? error.message : 'Capture failed';
        status = 'Capture failed';
      } finally {
        busyCapture = false;
      }

      return;
    }

    if (captureSession.status === 'selecting') {
      return;
    }

    try {
      status = `Starting ${mode} capture…`;
      suspendPositionPersist = true;
      const started = await captureSessionStart(mode);
      captureSession = {
        status: 'selecting',
        sessionId: started.sessionId,
        mode
      };
      status = mode === 'area' ? 'Drag to select a region' : 'Click a window to capture';
    } catch (error) {
      suspendPositionPersist = false;
      errorMessage = error instanceof Error ? error.message : 'Failed to start capture session';
      status = 'Capture failed';
    }
  }

  async function handleStopCapture(): Promise<void> {
    if (captureSession.status !== 'selecting') {
      return;
    }

    await captureSessionCancel(captureSession.sessionId);
  }

  function applyCaptureSessionResult(payload: CaptureSessionResultPayload): void {
    if (payload.result) {
      void refreshCaptures();
      selectedCaptureId = payload.result.id;
      status = 'Capture complete';
      errorMessage = '';
    } else if (payload.error) {
      errorMessage = payload.error;
      status = 'Capture failed';
    }

    captureSession = { status: 'idle' };
    suspendPositionPersist = false;
  }

  async function handleSaveAnnotation(captureId: string, doc: AnnotationDoc): Promise<void> {
    try {
      await captureUpdateAnnotations(captureId, doc);
      await refreshCaptures();
      status = 'Annotation saved';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to save annotation';
    }
  }

  async function handleExport(
    captureId: string,
    target: 'clipboard' | 'file' | 'share'
  ): Promise<void> {
    try {
      await captureExport(captureId, target);
      status = `Exported to ${target}`;
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : `Failed to export ${target}`;
    }
  }

  async function handleDeleteCapture(captureId: string): Promise<void> {
    try {
      await captureDelete(captureId);
      await refreshCaptures();
      status = 'Capture deleted';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to delete capture';
    }
  }

  async function handleRunAi(mode: AIOptimizeMode, prompt?: string): Promise<void> {
    loadingAi = true;
    errorMessage = '';

    try {
      const result = await aiOptimize({
        mode,
        prompt,
        captureId: selectedCapture?.id
      });
      aiOutput = result.content;
      status = 'AI result ready';
    } catch (error) {
      aiOutput = '';
      errorMessage = error instanceof Error ? error.message : 'AI request failed';
    } finally {
      loadingAi = false;
    }
  }

  async function handleSaveSettings(patch: Partial<AppSettings>): Promise<void> {
    try {
      settings = await settingsSet(patch);
      status = 'Settings updated';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to save settings';
    }
  }

  async function handleSaveOpenAiKey(apiKey: string): Promise<void> {
    try {
      await openAiKeySet(apiKey);
      const keyStatus = await openAiKeyStatus();
      aiConfigured = keyStatus.configured;
      status = 'OpenAI key saved';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to save OpenAI key';
    }
  }

  async function handleCreateAction(name: string, template: string): Promise<void> {
    try {
      const action = await upsertAction({
        id: crypto.randomUUID(),
        enabled: true,
        name,
        template
      });
      actions = [action, ...actions];
      status = 'Action created';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to create action';
    }
  }

  async function handleRunAction(actionId: string, captureId: string): Promise<void> {
    try {
      const result = await actionRun(actionId, captureId);
      aiOutput = result.output;
      openAiDialog = true;
      status = 'Custom action completed';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Action failed';
    }
  }

  async function handleDeleteAction(actionId: string): Promise<void> {
    try {
      await deleteAction(actionId);
      actions = actions.filter((action) => action.id !== actionId);
      status = 'Action deleted';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to delete action';
    }
  }

  async function handleOpenSystemPreferences(
    section: 'screen_recording' | 'accessibility'
  ): Promise<void> {
    try {
      await openSystemPreferences(section);
      status =
        section === 'screen_recording'
          ? 'Opened Screen Recording settings'
          : 'Opened Accessibility settings';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to open system settings';
    }
  }

  async function handleRequestScreenRecording(): Promise<void> {
    try {
      const result = await capturePermissionRequest();
      screenRecordingGranted = result.granted;
      if (!result.granted) {
        await handleOpenSystemPreferences('screen_recording');
      } else {
        status = 'Screen Recording granted';
      }
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to request Screen Recording';
    }
  }

  async function handleCompleteOnboarding(): Promise<void> {
    if (!settings) {
      return;
    }

    try {
      settings = await settingsSet({ onboardingCompleted: true });
      status = 'Onboarding completed';
    } catch (error) {
      errorMessage = error instanceof Error ? error.message : 'Failed to complete onboarding';
    }
  }

  onMount(() => {
    if (overlayContext) {
      document.body.classList.add('overlay-mode');
      return () => {
        document.body.classList.remove('overlay-mode');
      };
    }

    document.body.classList.remove('overlay-mode');

    let disposed = false;
    const cleanups: Array<() => void> = [];

    function onKeyDown(event: KeyboardEvent): void {
      if (
        captureSession.status === 'selecting' &&
        (event.key === 'Escape' || (event.key === '.' && (event.metaKey || event.ctrlKey)))
      ) {
        event.preventDefault();
        void handleStopCapture();
      }
    }

    window.addEventListener('keydown', onKeyDown);
    cleanups.push(() => window.removeEventListener('keydown', onKeyDown));

    void (async () => {
      await boot();

      const appWindow = getCurrentWindow();

      const unlistenMove = await appWindow.onMoved((event) => {
        if (
          disposed ||
          captureSession.status === 'selecting' ||
          suspendPositionPersist ||
          !dragPersistArmed
        ) {
          return;
        }

        touchDragPersist();
        schedulePositionPersist(event.payload.x, event.payload.y);
      });
      cleanups.push(unlistenMove);

      const unlistenStarted = await listen<CaptureSessionStartedPayload>('capture-session-started', (event) => {
        if (disposed) {
          return;
        }

        captureSession = {
          status: 'selecting',
          sessionId: event.payload.sessionId,
          mode: event.payload.mode
        };

        suspendPositionPersist = true;
        status =
          event.payload.mode === 'area' ? 'Drag to select a region' : 'Click a window to capture';
      });
      cleanups.push(unlistenStarted);

      const unlistenResult = await listen<CaptureSessionResultPayload>('capture-session-result', (event) => {
        if (disposed) {
          return;
        }

        applyCaptureSessionResult(event.payload);
      });
      cleanups.push(unlistenResult);

      const unlistenCancelled = await listen<{ sessionId: string }>('capture-session-cancelled', () => {
        if (disposed) {
          return;
        }

        if (captureSession.status === 'selecting') {
          captureSession = { status: 'idle' };
          suspendPositionPersist = false;
          dragPersistArmed = false;
          status = 'Capture cancelled';
        }
      });
      cleanups.push(unlistenCancelled);

      const unlistenFinished = await listen<{ sessionId: string }>('capture-session-finished', () => {
        if (disposed) {
          return;
        }
        dragPersistArmed = false;
        suspendPositionPersist = false;
      });
      cleanups.push(unlistenFinished);
    })();

    return () => {
      disposed = true;
      clearTimeout(positionPersistTimer);
      clearTimeout(dragPersistDisarmTimer);
      for (const cleanup of cleanups) {
        cleanup();
      }
    };
  });
</script>

{#if overlayContext}
  <CaptureOverlay
    sessionId={overlayContext.sessionId}
    mode={overlayContext.mode}
    displayId={overlayContext.displayId}
  />
{:else}
  {#if selectingCapture && captureSession.status === 'selecting'}
    <main class="h-screen w-screen p-2">
      <CapturePill mode={captureSession.mode} onStop={() => void handleStopCapture()} />
    </main>
  {:else}
    <main class="mx-auto flex h-screen w-full max-w-[1220px] flex-col p-4">
      <Card class="relative flex min-h-0 flex-1 flex-col p-3">
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="mb-2 h-8 w-full rounded-md bg-background/35"
          onmousedown={(event: MouseEvent) => void handleMainWindowDragStart(event)}
        ></div>

        <div class="flex items-center justify-between gap-3">
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="flex flex-1 items-center gap-3"
            onmousedown={(event: MouseEvent) => void handleMainWindowDragStart(event)}
          >
            <div class="rounded-lg bg-accent/15 p-2 text-accent">
              <AppWindowMac size={16} />
            </div>
            <div>
              <h1 class="text-sm font-semibold tracking-wide">Sniper</h1>
              <p class="text-xs text-muted-foreground">macOS capture + annotate + AI workflow</p>
            </div>
          </div>

          <div class="flex items-center gap-2" data-no-drag>
            <Badge>{status}</Badge>
            <ActionsPopover
              {actions}
              {selectedCaptureId}
              onRun={handleRunAction}
              onCreate={handleCreateAction}
              onDelete={handleDeleteAction}
            />
          </div>
        </div>

        <Separator class="my-3" />

        <div data-no-drag>
          <Toolbar
            busy={busyCapture}
            onCapture={handleCapture}
            onOpenHistory={() => (openHistorySheet = true)}
            onOpenAi={() => (openAiDialog = true)}
            onOpenSettings={() => (openSettingsDialog = true)}
            onCreateAction={() =>
              void handleCreateAction(
                'Quick summarize',
                'Summarize this screenshot and propose next actions: {{image_path}}'
              )}
          />
        </div>

        {#if errorMessage}
          <div class="mt-3 rounded-md border border-destructive/40 bg-destructive/10 p-2 text-sm">
            {errorMessage}
          </div>
        {/if}

        <div class="mt-3 min-h-0 flex-1" data-no-drag>
          <AnnotationEditor capture={selectedCapture} onSave={handleSaveAnnotation} onExport={handleExport} />
        </div>

        <div class="mt-3 flex items-center justify-between rounded-lg border border-border bg-background/70 p-2 text-xs text-muted-foreground">
          <div class="inline-flex items-center gap-2">
            <Sparkles size={13} />
            AI {aiConfigured ? 'configured' : 'not configured'}
          </div>
          {#if loadingAi}
            <div class="inline-flex items-center gap-1">
              <Loader class="animate-spin" size={13} />
              Running AI
            </div>
          {/if}
          <Button size="sm" variant="outline" onclick={() => (openAiDialog = true)}>Open AI panel</Button>
        </div>

        <OnboardingCard
          visible={showOnboarding}
          {aiConfigured}
          {hasCapture}
          {screenRecordingGranted}
          captureBusy={busyCapture}
          onRequestScreenRecording={() => void handleRequestScreenRecording()}
          onOpenScreenRecording={() => void handleOpenSystemPreferences('screen_recording')}
          onOpenAccessibility={() => void handleOpenSystemPreferences('accessibility')}
          onTryCapture={() => void handleCapture('area')}
          onOpenSettings={() => (openSettingsDialog = true)}
          onComplete={() => void handleCompleteOnboarding()}
          onSkip={() => void handleCompleteOnboarding()}
        />
      </Card>
    </main>

    <HistorySheet
      bind:open={openHistorySheet}
      {captures}
      {selectedCaptureId}
      onSelectCapture={(id: string) => (selectedCaptureId = id)}
      onDeleteCapture={handleDeleteCapture}
      onExport={handleExport}
    />

    <AiPanel
      bind:open={openAiDialog}
      {aiConfigured}
      output={aiOutput}
      loading={loadingAi}
      onRun={handleRunAi}
    />

    <SettingsDialog
      bind:open={openSettingsDialog}
      {settings}
      {aiConfigured}
      onSaveSettings={handleSaveSettings}
      onSaveOpenAiKey={handleSaveOpenAiKey}
    />
  {/if}
{/if}
