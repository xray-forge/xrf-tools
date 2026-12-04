import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ViewportOverlay } from "@xrf/ui/media/viewport-overlay";
import { ReactElement } from "react";

import { formatLevelFacing, formatLevelPosition, ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { LevelCameraService } from "@/core/level/services/level-camera";

/**
 * Where the camera stands, over the scene it is standing in.
 */
export function LevelViewportCoordinates({
  "data-testid": dataTestId = "level-viewport-coordinates",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const camera: Nullable<ILevelCamera> = useInjection(LevelCameraService).reading;

  if (!camera) {
    return <></>;
  }

  return (
    <ViewportOverlay data-testid={dataTestId} id={id} className={className} corner={"bottom-right"}>
      <div>{formatLevelPosition(camera)}</div>
      <div>{formatLevelFacing(camera)}</div>
    </ViewportOverlay>
  );
}
