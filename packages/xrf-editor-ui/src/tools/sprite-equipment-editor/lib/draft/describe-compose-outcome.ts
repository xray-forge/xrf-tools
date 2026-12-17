import { formatCount } from "@xrf/format";
import { EquipmentSheetDrafting } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * What the notification centre says when making a sheet from its items ends.
 *
 * @param sheet - What the open sheet is called.
 * @param outcome - How the run ended.
 * @returns What to record about it.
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
    title: `Made a sheet of ${formatCount(result?.draft?.pictures.length ?? 0)} icon(s)`,
  };
}
