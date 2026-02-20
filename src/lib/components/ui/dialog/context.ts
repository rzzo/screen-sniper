import { getContext, setContext } from 'svelte';

export const DIALOG_CONTEXT = Symbol('dialog-context');

export type DialogContextValue = {
  readonly open: boolean;
  setOpen: (next: boolean) => void;
};

export function setDialogContext(value: DialogContextValue): void {
  setContext(DIALOG_CONTEXT, value);
}

export function getDialogContext(): DialogContextValue {
  const value = getContext<DialogContextValue>(DIALOG_CONTEXT);
  if (!value) {
    throw new Error('Dialog component must be used within Dialog.Root');
  }

  return value;
}
