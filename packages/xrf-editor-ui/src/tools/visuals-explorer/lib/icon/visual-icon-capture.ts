import {
  RENDER_OBJECT_DEFAULT_SETTLE_FRAMES,
  RENDER_OBJECT_DEFAULT_SUPERSAMPLING,
  RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
  RenderObjectCapture,
  RenderObjectLook,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { IVisualCameraFit } from "@/core/visuals/lib/visual-views";
import { IVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

/**
 * @param settings - How the icon is turned, lit and sized.
 * @param fit - The sphere the model is drawn within as it stands.
 * @returns The picture to ask the renderer for, which its viewport can also show live.
 */
export function toVisualIconCapture(settings: IVisualIconSettings, fit: IVisualCameraFit): RenderObjectCapture {
  const { columns, density, fieldOfView, look, margin, pitch, roll, rows, yaw } = settings;

  return {
    center: [...fit.center],
    fieldOfView,
    height: rows * density,
    // The contract's own type, whose colours are only not marked read-only.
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
