import { EXrayMountMode, XrayMountMode, XrayRoot, XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

/**
 * Default way to read a picked path.
 *
 * `auto` detects an installation with its volumes, a bare volume set or a loose tree. Without it, an installation's
 * `db` directory would mount its volumes as plain files and hold no assets.
 */
export const DEFAULT_MOUNT_MODE: XrayMountMode = EXrayMountMode.AUTO;

/**
 * Creates a roots spec with every path read the default way.
 *
 * Roots are searched in the given order and the first match wins, so a loose gamedata tree overrides the installation
 * after it.
 *
 * @param roots - Paths to search, highest priority first; empty entries are dropped.
 * @param asset - Asset whose own root and installation are searched before them.
 * @returns A roots spec the backend can mount.
 */
export function createRoots(roots: Array<Nullable<string>>, asset: Nullable<string> = null): XrayRoots {
  return {
    asset,
    roots: roots
      .filter((root: Nullable<string>): root is string => Boolean(root))
      .map((root: string) => createRoot(root)),
  };
}

/**
 * Creates one root of a spec.
 *
 * @param path - Path to search.
 * @param mode - Way to read the path; `auto` by default.
 * @returns The root.
 */
export function createRoot(path: string, mode: XrayMountMode = DEFAULT_MOUNT_MODE): XrayRoot {
  return { mode, path };
}

/**
 * Describes roots for a log line or a message, as `XrayRoots::describe` does in Rust.
 *
 * @param roots - Roots to describe.
 * @returns The paths, comma separated, or the subject asset when there are none.
 */
export function describeRoots(roots: XrayRoots): string {
  if (!roots.roots.length) {
    return roots.asset ?? "<no roots>";
  }

  return roots.roots.map((root: XrayRoot) => root.path).join(", ");
}
