import { Nullable } from "@xrf/types";
import { createContext, useContext } from "react";

/**
 * Element that receives the active application's toolbar.
 */
export const EditorToolbarHostContext = createContext<Nullable<HTMLElement>>(null);

/**
 * Returns the element that receives the active application's toolbar, or null before the frame mounts it.
 */
export function useEditorToolbarHost(): Nullable<HTMLElement> {
  return useContext(EditorToolbarHostContext);
}
