import { RenderRect } from "@xrf/ipc/types/xrf-renderer-contract";

import { ICssBox } from "@/lib/dom/css-box";

/**
 * Converts a box of the page to device pixels of the window's client area.
 *
 * Each edge is rounded on its own, so two boxes that share an edge still share it on the device.
 *
 * @param box - Box in CSS pixels.
 * @param scale - Device pixels per CSS pixel.
 */
export function toNativeRect(box: ICssBox, scale: number): RenderRect {
  const left: number = Math.round(box.left * scale);
  const top: number = Math.round(box.top * scale);

  return {
    height: Math.max(0, Math.round(box.bottom * scale) - top),
    width: Math.max(0, Math.round(box.right * scale) - left),
    x: left,
    y: top,
  };
}
