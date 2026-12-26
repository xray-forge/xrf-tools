import { EToolId } from "@/core/routing/tool";
import { getFieldValueStorageKey, useStoredValue } from "@/core/storage";
import { PATH_LIST_CODEC } from "@/core/ui/form/path-list-codec";

export interface IRememberedPathsOptions {
  /** Tool that owns this field. */
  tool: EToolId;
  /** Name of the field, unique only within its tool, for example `objects`. */
  id: string;
}

/**
 * Keeps a list of paths between sessions.
 *
 * It uses the storage key of a path field with the same id and {@link PATH_LIST_CODEC}, so a hand-over can fill it.
 *
 * @param options - Field identity.
 * @param options.tool - Tool the field belongs to, which scopes its storage.
 * @param options.id - Field name within that tool.
 * @returns The paths, empty when none were stored, and a setter that also stores them.
 */
export function useRememberedPaths({
  tool,
  id,
}: IRememberedPathsOptions): [Array<string>, (paths: Array<string>) => void] {
  return useStoredValue(getFieldValueStorageKey(tool, id), PATH_LIST_CODEC);
}
