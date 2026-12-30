import {
  RENDER_OBJECT_DEFAULT_SETTLE_FRAMES,
  RENDER_OBJECT_DEFAULT_SUPERSAMPLING,
  RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
  RenderObjectCapture,
  RenderObjectLook,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { IVisualCameraFit } from "@/core/visuals/lib/visual-views";
import { IVisualIconSettings } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";

/**
 * Creates the picture request for an icon, which the viewport can also show live.
 *
 * @param settings - View, look and size of the icon.
 * @param fit - Bounding sphere of the model in its current pose.
 */
export function toVisualIconCapture(settings: IVisualIconSettings, fit: IVisualCameraFit): RenderObjectCapture {
  const { columns, density, fieldOfView, look, margin, pitch, roll, rows, yaw } = settings;

  return {
    center: [...fit.center],
    fieldOfView,
    height: rows * density,
    // The cast only drops the read-only mark of the colours.
    look: look as RenderObjectLook,
    margin,
    pitch,
    radius: fit.radius,
    roll,
    settleFrames: RENDER_OBJECT_DEFAULT_SETTLE_FRAMES,
    supersampling: RENDER_OBJECT_DEFAULT_SUPERSAMPLING,
    textureFiltering: RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
    time: 0,
    width: columns * density,
    yaw,
  };
}
