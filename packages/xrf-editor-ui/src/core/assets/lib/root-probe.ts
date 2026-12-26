import { EXrayRootKind, XrayRootProbe } from "@xrf/ipc/types/xrf-vfs";
import { assertExhaustive } from "@xrf/types";

/**
 * Describes in one line what a probed path is.
 *
 * @param probe - Result of the backend's probe.
 * @returns The description, or the reason the path cannot be opened.
 */
export function describeRootProbe(probe: XrayRootProbe): string {
  // Checked first, because an installation whose archives mix formats still reports its kind, but without sources.
  if (probe.error) {
    return probe.error;
  }

  switch (probe.kind) {
    case EXrayRootKind.INSTALLATION:
      return `Game installation, ${countOf(probe.mounts, "source")}`;

    case EXrayRootKind.VOLUMES:
      return "Archive volumes";

    case EXrayRootKind.ROOT:
      return `Game data: ${probe.evidence.join(", ")}`;

    case EXrayRootKind.UNRECOGNIZED:
      return "Nothing here looks like game data";

    case EXrayRootKind.MISSING:
      return "Path does not exist";

    default:
      return assertExhaustive(probe.kind);
  }
}

function countOf(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}
