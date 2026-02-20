import { writable } from 'svelte/store';
import type { Action, AppSettings, CaptureRecord } from '$lib/types/domain';

export type ScreenState = {
  captures: CaptureRecord[];
  selectedCaptureId: string | null;
  actions: Action[];
  settings: AppSettings | null;
  aiConfigured: boolean;
};

const initialState: ScreenState = {
  captures: [],
  selectedCaptureId: null,
  actions: [],
  settings: null,
  aiConfigured: false
};

export const appState = writable<ScreenState>(initialState);

export function selectCapture(captureId: string | null): void {
  appState.update((state) => ({ ...state, selectedCaptureId: captureId }));
}
