import {
  EditorSearchableNavList as EditorSearchableNavListBody,
  IEditorSearchableNavListHeading,
  IEditorSearchableNavListProps,
} from "@xrf/ui/editor/searchable-nav-list";
import { ReactElement } from "react";

import { EditorSearchHeader } from "@/core/shell/chrome/EditorSearchHeader";

function renderHeading(heading: IEditorSearchableNavListHeading): ReactElement {
  return <EditorSearchHeader {...heading} />;
}

/**
 * A searchable nav list headed as a docked panel: the search chord, the field the focus command reaches, and the
 * panel's close action.
 */
export function EditorSearchableNavList<T>(
  props: Omit<IEditorSearchableNavListProps<T>, "renderHeading">
): ReactElement {
  return <EditorSearchableNavListBody<T> {...props} renderHeading={renderHeading} />;
}
