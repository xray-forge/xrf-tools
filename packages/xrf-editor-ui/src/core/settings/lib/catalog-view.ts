import { Nullable } from "@xrf/types";

/**
 * Views of the home catalog, in the order its switch shows them.
 */
const CATALOG_VIEWS = ["rows", "grid"] as const;

export type TCatalogView = (typeof CATALOG_VIEWS)[number];

/**
 * View of a first run; the dense rows fit the whole catalog on screen.
 */
const DEFAULT_CATALOG_VIEW: TCatalogView = "rows";

/**
 * Converts a stored value to a catalog view, or to `DEFAULT_CATALOG_VIEW` when it is absent or unknown.
 */
export function toCatalogView(value: Nullable<string>): TCatalogView {
  return CATALOG_VIEWS.find((view: TCatalogView) => view === value) ?? DEFAULT_CATALOG_VIEW;
}
