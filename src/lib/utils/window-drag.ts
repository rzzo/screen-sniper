import { getCurrentWindow } from '@tauri-apps/api/window';

type DragPointerEvent = PointerEvent | MouseEvent;

export type StartWindowDragOptions = {
  disabled?: boolean;
};

const DEBUG_DRAG = false;

function debugDrag(message: string, payload?: unknown): void {
  if (!DEBUG_DRAG) {
    return;
  }
  console.debug(`[window-drag] ${message}`, payload);
}

export async function startWindowDrag(
  event: DragPointerEvent,
  opts: StartWindowDragOptions = {}
): Promise<boolean> {
  if (opts.disabled) {
    debugDrag('skip: disabled');
    return false;
  }

  if (event.button !== 0) {
    debugDrag('skip: non-left click', { button: event.button });
    return false;
  }

  const target = event.target;
  if (target instanceof Element && target.closest('[data-no-drag]')) {
    debugDrag('skip: data-no-drag target');
    return false;
  }

  event.preventDefault();
  debugDrag('attempt: start dragging');

  const appWindow = getCurrentWindow();
  try {
    await appWindow.startDragging();
    debugDrag('success: start dragging');
    return true;
  } catch (error) {
    debugDrag('retry: start dragging after focus', error);

    try {
      await appWindow.setFocus();
      await appWindow.startDragging();
      debugDrag('success: retry start dragging');
      return true;
    } catch (retryError) {
      debugDrag('failure: retry start dragging', retryError);
      return false;
    }
  }
}
