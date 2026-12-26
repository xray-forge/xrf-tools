import { IStoredValueCodec, jsonCodec } from "@/core/storage";

/**
 * Codec of a remembered list of paths: a JSON list, or no key for an empty one.
 *
 * List fields and hand-overs share it, so both use the same format.
 */
export const PATH_LIST_CODEC: IStoredValueCodec<Array<string>> = jsonCodec(
  (parsed: unknown): Array<string> =>
    Array.isArray(parsed) ? parsed.filter((path: unknown): path is string => typeof path === "string") : [],
  (paths: Array<string>) => (paths.length > 0 ? JSON.stringify(paths) : null)
);
