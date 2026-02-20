import { getContext, setContext } from 'svelte';

export const DROPDOWN_CONTEXT = Symbol('dropdown-context');

export type DropdownContextValue = {
  readonly open: boolean;
  setOpen: (next: boolean) => void;
};

export function setDropdownContext(value: DropdownContextValue): void {
  setContext(DROPDOWN_CONTEXT, value);
}

export function getDropdownContext(): DropdownContextValue {
  const value = getContext<DropdownContextValue>(DROPDOWN_CONTEXT);
  if (!value) {
    throw new Error('DropdownMenu components must be within DropdownMenu.Root');
  }

  return value;
}
