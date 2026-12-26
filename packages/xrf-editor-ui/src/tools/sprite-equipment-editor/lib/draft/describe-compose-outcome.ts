import { formatCount } from "@xrf/format";
import { EquipmentSheetDrafting } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes for the notification centre how making a new sheet ended.
 *
 * @param sheet - Path or reference of the open sheet.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeComposeOutcome(sheet: string, outcome: IJobOutcome<EquipmentSheetDrafting>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not make the sheet", sheet, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: sheet,
      severity: ENotificationSeverity.INFO,
      title: "Stopped making the sheet",
    };
  }

  return {
    details: ["Nothing is written until it is saved.", sheet].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: `Made a sheet of ${formatCount(result?.draft?.entries.length ?? 0)} icon(s)`,
  };
}
