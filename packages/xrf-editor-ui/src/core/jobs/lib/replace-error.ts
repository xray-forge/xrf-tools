import { Nullable } from "@xrf/types";

/**
 * Ending of every refusal by `xrf-fs`' `WrittenFiles` to replace existing files.
 */
const REPLACE_REFUSAL: string = "force it to replace them";

/**
 * Returns whether a run was refused only over existing files, which a forced run replaces.
 *
 * @param error - Failure reason, or null when the run did not fail.
 */
export function isReplaceError(error: Nullable<Error>): boolean {
  return error !== null && error.message.includes(REPLACE_REFUSAL);
}
