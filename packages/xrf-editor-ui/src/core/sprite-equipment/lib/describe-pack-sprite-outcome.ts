import { formatCount } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { EquipmentSpritePackResult } from "@xrf/ipc/types/xrf-sprite";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes for the notification centre how an equipment sprite pack ended.
 *
 * A cancelled run wrote nothing, because the sheet is saved in one step at the end.
 *
 * @param output - File the sprite sheet is written to.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describePackSpriteOutcome(output: string, outcome: IJobOutcome<EquipmentSpritePackResult>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not pack equipment sprite", output, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: ["Nothing was written; the sheet is saved only once every icon is drawn.", output].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped packing equipment sprite",
    };
  }

  return {
    details: output,
    severity: result?.skippedCount ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: result?.skippedCount
      ? `Packed ${formatCount(result.packedCount)} icon(s), ${formatCount(result.skippedCount)} without an image`
      : `Packed ${formatCount(result?.packedCount ?? 0)} icon(s)`,
  };
}
