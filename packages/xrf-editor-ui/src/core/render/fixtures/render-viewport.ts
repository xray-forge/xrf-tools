import { XrfApplicationError } from "@xrf/errors";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { getMockChannelsHandedTo, MockChannel } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-editor-render";
import { Optional } from "@xrf/types";

/**
 * @returns The channel the last viewport attached was handed for its events, whatever other channels the services
 *   opened beside it.
 */
export function getMockViewportEvents(): MockChannel<ViewportEvent> {
  const events: Optional<MockChannel<unknown>> = getMockChannelsHandedTo(ERenderCommand.ATTACH_VIEWPORT).at(-1);

  if (!events) {
    throw new XrfApplicationError("No viewport was attached.");
  }

  return events as MockChannel<ViewportEvent>;
}
