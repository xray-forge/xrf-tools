import { formatCount } from "@xrf/format";
import { ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { listIncompletePatchVolumes } from "@/tools/archives-patcher/lib/incomplete-patch-volumes";

/**
 * Describes the result of a comparison or a patch in one line.
 *
 * @param result - Report of the run, finished or cancelled.
 * @returns Headline for the result.
 */
export function describePatchHeadline(result: ArchivePatchResult): string {
  if (result.outcome === EJobOutcome.CANCELLED) {
    const incomplete: number = listIncompletePatchVolumes(result).length;

    return incomplete
      ? `Stopped publishing. ${formatCount(incomplete)} incomplete volume(s) were left in the output.`
      : "Stopped. Nothing was published, and some differences may be missing.";
  }

  const carried: number = result.added.length + result.modified.length;

  switch (result.publication.kind) {
    case "published":
      return `Published ${formatCount(carried)} entry(s) into ${result.publication.volumes.length} volume(s)`;

    case "unnecessary":
      return "Nothing differs, so no patch was written";

    default:
      return carried
        ? `${formatCount(carried)} entry(s) would be carried into a patch`
        : "Nothing differs between the two worlds";
  }
}
