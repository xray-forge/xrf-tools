import { TextureDescriptorForm } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useId } from "react";

/**
 * Classes that mark the row of a revealed field.
 */
const REVEALED_CLASS_NAME: string = "rounded-surface bg-action-selected transition-colors";

/**
 * Props of a field's row, by which a revealed field is found and marked.
 */
export interface IRevealedFieldProps {
  id: string;
  className?: string;
}

/**
 * Marks the fields an undo or a redo changed and scrolls to the first one.
 *
 * A field is never focused, since a focused text field would take the next undo as its own.
 *
 * @param revealed - Fields to mark, or null for none.
 * @returns Function that returns the row props of a field.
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
