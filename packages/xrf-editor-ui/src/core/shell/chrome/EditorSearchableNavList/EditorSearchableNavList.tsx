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
 * Searchable nav list with a panel header: the search field with its chord, and the close action.
 */
export function EditorSearchableNavList<T>(
  props: Omit<IEditorSearchableNavListProps<T>, "renderHeading">
): ReactElement {
  return <EditorSearchableNavListBody<T> {...props} renderHeading={renderHeading} />;
}
