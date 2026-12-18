import { TextureDescriptorForm } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useId, useState } from "react";

import { IEditedPart } from "@/core/editing";

/** How long a field an undo or a redo changed stays marked, in milliseconds. */
const REVEAL_DURATION: number = 1500;

/** How a revealed field's row is marked. */
const REVEALED_CLASS_NAME: string = "rounded-surface bg-action-selected transition-colors";

const NONE: ReadonlySet<keyof TextureDescriptorForm> = new Set();

/** What a field's row carries, so an undo or a redo of it finds and marks the row. */
export interface IRevealedFieldProps {
  id: string;
  className?: string;
}

/**
 * Shows the fields an undo or a redo changed: the first scrolled into view, and every one marked for a moment. A field
 * is never focused, which would hand the next undo to the text field's own.
 *
 * @param fields - The descriptor's fields.
 * @returns What each field's row carries.
 */
export function useRevealedFields(
  fields: IEditedPart<TextureDescriptorForm>
): (key: keyof TextureDescriptorForm) => IRevealedFieldProps {
  const prefix: string = useId();
  const [revealed, setRevealed] = useState<ReadonlySet<keyof TextureDescriptorForm>>(NONE);

  const getId = useCallback((key: keyof TextureDescriptorForm) => `${prefix}-${key}`, [prefix]);

  useEffect(() => {
    let timer: Nullable<ReturnType<typeof setTimeout>> = null;

    const stop: () => void = fields.onReveal((keys: ReadonlyArray<keyof TextureDescriptorForm>) => {
      setRevealed(new Set(keys));
      document.getElementById(getId(keys[0]))?.scrollIntoView({ block: "nearest" });

      if (timer) {
        clearTimeout(timer);
      }

      timer = setTimeout(() => setRevealed(NONE), REVEAL_DURATION);
    });

    return () => {
      stop();

      if (timer) {
        clearTimeout(timer);
      }
    };
  }, [fields, getId]);

  return useCallback(
    (key: keyof TextureDescriptorForm) => ({
      className: revealed.has(key) ? REVEALED_CLASS_NAME : undefined,
      id: getId(key),
    }),
    [getId, revealed]
  );
}
