import { getContext, setContext } from 'svelte';

export const POPOVER_CONTEXT = Symbol('popover-context');

export type PopoverContextValue = {
  readonly open: boolean;
  setOpen: (next: boolean) => void;
};

export function setPopoverContext(value: PopoverContextValue): void {
  setContext(POPOVER_CONTEXT, value);
}

export function getPopoverContext(): PopoverContextValue {
  const value = getContext<PopoverContextValue>(POPOVER_CONTEXT);
  if (!value) {
    throw new Error('Popover components must be used within Popover.Root');
  }

  return value;
}
