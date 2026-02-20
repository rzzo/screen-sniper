import { describe, expect, it } from 'vitest';
import { annotationReducer, createInitialAnnotationState } from './annotation-reducer';

describe('annotationReducer', () => {
  it('adds and undoes annotation items', () => {
    const start = createInitialAnnotationState(100, 100);
    const added = annotationReducer(start, {
      type: 'add',
      item: {
        id: '1',
        kind: 'rect',
        x: 1,
        y: 2,
        width: 20,
        height: 10,
        color: '#ff0000',
        strokeWidth: 2
      }
    });

    expect(added.present.items).toHaveLength(1);

    const undone = annotationReducer(added, { type: 'undo' });
    expect(undone.present.items).toHaveLength(0);
  });

  it('redos after undo', () => {
    const start = createInitialAnnotationState(100, 100);
    const one = annotationReducer(start, {
      type: 'add',
      item: {
        id: 'a',
        kind: 'text',
        x: 0,
        y: 0,
        text: 'hello',
        color: '#222',
        fontSize: 16
      }
    });

    const undone = annotationReducer(one, { type: 'undo' });
    const redone = annotationReducer(undone, { type: 'redo' });

    expect(redone.present.items).toHaveLength(1);
    expect(redone.present.items[0]?.id).toBe('a');
  });
});
