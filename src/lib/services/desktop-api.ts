import { invoke } from '@tauri-apps/api/core';
import type {
  Action,
  ActionRunResult,
  AIOptimizeInput,
  AIOptimizeOutput,
  AnnotationDoc,
  AppSettings,
  CapturePermissionRequestResult,
  CapturePermissionStatus,
  CaptureRect,
  CaptureSessionStartResult,
  CaptureMode,
  CapturePage,
  CaptureResult,
  DisplayInfo,
  ExportOptions,
  ExportResult,
  ExportTarget,
  WindowCandidate
} from '$lib/types/domain';

export async function captureStart(mode: CaptureMode): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_start', { mode });
}

export async function captureList(limit = 30, cursor?: string): Promise<CapturePage> {
  return invoke<CapturePage>('capture_list', { limit, cursor });
}

export async function captureUpdateAnnotations(captureId: string, doc: AnnotationDoc): Promise<void> {
  return invoke<void>('capture_update_annotations', { captureId, doc });
}

export async function captureExport(
  captureId: string,
  target: ExportTarget,
  options?: ExportOptions
): Promise<ExportResult> {
  return invoke<ExportResult>('capture_export', { captureId, target, options });
}

export async function captureDelete(captureId: string): Promise<void> {
  return invoke<void>('capture_delete', { captureId });
}

export async function capturePreview(captureId: string): Promise<string> {
  return invoke<string>('capture_preview', { captureId });
}

export async function capturePermissionStatus(): Promise<CapturePermissionStatus> {
  return invoke<CapturePermissionStatus>('capture_permission_status');
}

export async function capturePermissionRequest(): Promise<CapturePermissionRequestResult> {
  return invoke<CapturePermissionRequestResult>('capture_permission_request');
}

export async function captureDisplays(): Promise<DisplayInfo[]> {
  return invoke<DisplayInfo[]>('capture_displays');
}

export async function captureWindows(): Promise<WindowCandidate[]> {
  return invoke<WindowCandidate[]>('capture_windows');
}

export async function captureNativeFullscreen(displayId?: number): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_native_fullscreen', { displayId });
}

export async function captureNativeRect(displayId: number, rect: CaptureRect): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_native_rect', { displayId, rect });
}

export async function captureNativeWindow(windowId: number): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_native_window', { windowId });
}

export async function captureSessionStart(mode: Extract<CaptureMode, 'area' | 'window'>): Promise<CaptureSessionStartResult> {
  return invoke<CaptureSessionStartResult>('capture_session_start', { mode });
}

export async function captureSessionCancel(sessionId: string): Promise<void> {
  return invoke<void>('capture_session_cancel', { sessionId });
}

export async function captureSessionCommitArea(
  sessionId: string,
  displayId: number,
  rect: CaptureRect
): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_session_commit_area', { sessionId, displayId, rect });
}

export async function captureSessionCommitWindow(
  sessionId: string,
  windowId: number
): Promise<CaptureResult> {
  return invoke<CaptureResult>('capture_session_commit_window', { sessionId, windowId });
}

export async function listActions(): Promise<Action[]> {
  return invoke<Action[]>('action_list');
}

export async function upsertAction(action: Omit<Action, 'createdAt'>): Promise<Action> {
  return invoke<Action>('action_upsert', { action });
}

export async function deleteAction(actionId: string): Promise<void> {
  return invoke<void>('action_delete', { actionId });
}

export async function actionRun(actionId: string, captureId: string): Promise<ActionRunResult> {
  return invoke<ActionRunResult>('action_run', { actionId, captureId });
}

export async function aiOptimize(input: AIOptimizeInput): Promise<AIOptimizeOutput> {
  return invoke<AIOptimizeOutput>('ai_optimize', { input });
}

export async function settingsGet(): Promise<AppSettings> {
  return invoke<AppSettings>('settings_get');
}

export async function settingsSet(patch: Partial<AppSettings>): Promise<AppSettings> {
  return invoke<AppSettings>('settings_set', { patch });
}

export async function openAiKeySet(apiKey: string): Promise<void> {
  return invoke<void>('openai_key_set', { apiKey });
}

export async function openAiKeyStatus(): Promise<{ configured: boolean }> {
  return invoke<{ configured: boolean }>('openai_key_status');
}

export async function toolbarShow(): Promise<void> {
  return invoke<void>('toolbar_show');
}

export async function openSystemPreferences(
  section: 'screen_recording' | 'accessibility'
): Promise<void> {
  return invoke<void>('open_system_preferences', { section });
}
