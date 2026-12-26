import { EXrayResolution, XrayAsset, XrayResolution } from "@xrf/ipc/types/xrf-vfs";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Returns the first asset a resolution located.
 *
 * A substituted reference counts, because the engine's dummy is a real file that the game renders.
 *
 * @param resolution - Outcome the backend reported for one reference.
 * @returns The located asset, or null when there is none.
 */
export function getLocatedAsset(resolution: XrayResolution): Nullable<XrayAsset> {
  return listLocatedAssets(resolution)[0] ?? null;
}

/**
 * Lists every asset a resolution located.
 *
 * A texture reference locates one file, but a motion reference may be a mask such as `wpn\wpn_ak74_*.omf`.
 *
 * @param resolution - Outcome the backend reported for one reference.
 * @returns The located assets, or none.
 */
export function listLocatedAssets(resolution: XrayResolution): Array<XrayAsset> {
  return resolution.kind === EXrayResolution.RESOLVED || resolution.kind === EXrayResolution.SUBSTITUTED
    ? resolution.assets
    : [];
}

/**
 * Describes the outcome of a reference in one line for the user.
 *
 * A resolved outcome names the search step that found it, and a substituted one says the placeholder is shown.
 *
 * @param resolution - Outcome the backend reported for one reference.
 * @returns The description.
 */
export function describeResolution(resolution: XrayResolution): string {
  switch (resolution.kind) {
    case EXrayResolution.RESOLVED:
      return `Resolved in ${resolution.searchPath}`;

    case EXrayResolution.SUBSTITUTED:
      return `Missing, showing the engine placeholder from ${resolution.searchPath}`;

    case EXrayResolution.MISSING:
      return "Not present in any searched source";

    case EXrayResolution.NO_SCOPE:
      return "No source was searchable for this visual";

    case EXrayResolution.REJECTED:
      return "Reference is not a usable asset path";

    default:
      return assertExhaustive(resolution);
  }
}
