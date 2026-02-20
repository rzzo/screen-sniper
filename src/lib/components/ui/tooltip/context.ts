import { getContext, setContext } from 'svelte';

export const TOOLTIP_CONTEXT = Symbol('tooltip-context');

export type TooltipContextValue = {
  readonly open: boolean;
  setOpen: (next: boolean) => void;
};

export function setTooltipContext(value: TooltipContextValue): void {
  setContext(TOOLTIP_CONTEXT, value);
}

export function getTooltipContext(): TooltipContextValue {
  const value = getContext<TooltipContextValue>(TOOLTIP_CONTEXT);
  if (!value) {
    throw new Error('Tooltip components must be used within Tooltip.Root');
  }

  return value;
}
