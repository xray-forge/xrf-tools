import { AsyncState } from "@xrf/async";
import { Nullable } from "@xrf/types";

import { ILevelResident } from "@/core/level/lib/render/level-resident";

/**
 * Describes why a panel has no data from the renderer yet.
 *
 * @param resident - State of reading what the resident level or scene draws.
 * @param subject - Data the panel waits for, such as "what it could not draw".
 * @param shown - Name of what the viewport shows.
 * @returns The text to show in its place, or null once the data is read.
 */
export function describeLevelResidentWait(
  resident: AsyncState<ILevelResident>,
  subject: string,
  shown: string = "the level"
): Nullable<string> {
  if (resident.isReady) {
    return null;
  }

  if (resident.isFailed) {
    const reason: string = resident.error?.message.replace(/\.$/, "") || "the renderer did not say why";

    return `Could not read ${subject}: ${reason}.`;
  }

  if (resident.isLoading) {
    return `Reading ${subject}…`;
  }

  return `Not read yet: the renderer says ${subject} once ${shown} is resident.`;
}
