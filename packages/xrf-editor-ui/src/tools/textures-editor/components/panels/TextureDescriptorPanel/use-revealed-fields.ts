import { TextureDescriptorForm } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useId } from "react";

/** How a revealed field's row is marked. */
const REVEALED_CLASS_NAME: string = "rounded-surface bg-action-selected transition-colors";

/** What a field's row carries, so an undo or a redo of it finds and marks the row. */
export interface IRevealedFieldProps {
  id: string;
  className?: string;
}

/**
 * Shows the fields an undo or a redo changed: the first scrolled into view, and every one marked while they are
 * revealed. A field is never focused, which would hand the next undo to the text field's own.
 *
 * @param revealed - The fields revealed now, or null.
 * @returns What each field's row carries.
 */
export function useRevealedFields(
  revealed: Nullable<ReadonlyArray<keyof TextureDescriptorForm>>
): (key: keyof TextureDescriptorForm) => IRevealedFieldProps {
  const prefix: string = useId();

  const getId = useCallback((key: keyof TextureDescriptorForm) => `${prefix}-${key}`, [prefix]);

  const toProps = useCallback(
    (key: keyof TextureDescriptorForm): IRevealedFieldProps => ({
      className: revealed?.includes(key) ? REVEALED_CLASS_NAME : undefined,
      id: getId(key),
    }),
    [getId, revealed]
  );

  useEffect(() => {
    if (revealed?.length) {
      document.getElementById(getId(revealed[0]))?.scrollIntoView({ block: "nearest" });
    }
  }, [getId, revealed]);

  return toProps;
}
