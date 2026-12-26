import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";
import { getFieldValueStorageKey, setLocalStorageValueSafe } from "@/core/storage";
import { PATH_LIST_CODEC } from "@/core/ui/form/path-list-codec";

/**
 * Value handed over to a field: a path, null to empty it, or the paths of a list field.
 */
export type THandedOverPath = Nullable<string> | ReadonlyArray<string>;

/**
 * Fills another tool's path fields before it opens, as if each path had been picked there.
 *
 * It works because `usePathField` and `useRememberedPaths` read their stored value on mount. A field given null or no
 * paths opens empty; an omitted one keeps its remembered value.
 *
 * @param tool - Tool the fields belong to.
 * @param fields - Path or paths of each field, by field id within that tool.
 */
export function handOverPathFields(tool: EToolId, fields: Readonly<Record<string, THandedOverPath>>): void {
  for (const [id, path] of Object.entries(fields)) {
    setLocalStorageValueSafe(
      getFieldValueStorageKey(tool, id),
      typeof path === "string" || path === null ? path : PATH_LIST_CODEC.write([...path])
    );
  }
}
