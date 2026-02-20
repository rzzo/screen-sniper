import type { AnnotationDoc, AnnotationItem } from '$lib/types/domain';

export type AnnotationState = {
  past: AnnotationDoc[];
  present: AnnotationDoc;
  future: AnnotationDoc[];
};

export type AnnotationAction =
  | { type: 'add'; item: AnnotationItem }
  | { type: 'update'; item: AnnotationItem }
  | { type: 'remove'; itemId: string }
  | { type: 'replace'; doc: AnnotationDoc }
  | { type: 'undo' }
  | { type: 'redo' }
  | { type: 'clear' };

export function createInitialAnnotationState(width: number, height: number): AnnotationState {
  return {
    past: [],
    present: {
      version: 1,
      canvas: { width, height },
      items: []
    },
    future: []
  };
}

function snapshot(doc: AnnotationDoc): AnnotationDoc {
  return {
    version: 1,
    canvas: { ...doc.canvas },
    items: doc.items.map((item) => ({ ...item }))
  };
}

function withNewPresent(state: AnnotationState, nextPresent: AnnotationDoc): AnnotationState {
  return {
    past: [...state.past, snapshot(state.present)],
    present: nextPresent,
    future: []
  };
}

export function annotationReducer(state: AnnotationState, action: AnnotationAction): AnnotationState {
  switch (action.type) {
    case 'add':
      return withNewPresent(state, {
        ...state.present,
        items: [...state.present.items, action.item]
      });
    case 'update':
      return withNewPresent(state, {
        ...state.present,
        items: state.present.items.map((item) => (item.id === action.item.id ? action.item : item))
      });
    case 'remove':
      return withNewPresent(state, {
        ...state.present,
        items: state.present.items.filter((item) => item.id !== action.itemId)
      });
    case 'replace':
      return {
        past: [],
        present: snapshot(action.doc),
        future: []
      };
    case 'clear':
      return withNewPresent(state, {
        ...state.present,
        items: []
      });
    case 'undo': {
      if (state.past.length === 0) {
        return state;
      }

      const previous = state.past[state.past.length - 1];
      return {
        past: state.past.slice(0, -1),
        present: snapshot(previous),
        future: [snapshot(state.present), ...state.future]
      };
    }
    case 'redo': {
      if (state.future.length === 0) {
        return state;
      }

      const next = state.future[0];
      return {
        past: [...state.past, snapshot(state.present)],
        present: snapshot(next),
        future: state.future.slice(1)
      };
    }
    default: {
      const exhaustive: never = action;
      throw new Error(`Unhandled annotation action: ${JSON.stringify(exhaustive)}`);
    }
  }
}
