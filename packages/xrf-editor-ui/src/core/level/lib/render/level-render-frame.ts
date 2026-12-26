import { ERenderOverlay, RenderOverlay } from "@xrf/ipc/types/xrf-renderer-contract";
import { toRawColor } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { ILevelBox, toBoxFloor, toBoxReach, toOriginReach } from "@/core/level/lib/extent/level-extent";
import { ILevelRenderConfig } from "@/core/level/lib/render/level-render-config";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { toNativeLines } from "@/core/render/lib/native/contract/native-overlay";
import { toRenderAxesLines, toRenderBoxLines, toRenderGridLines } from "@/core/render/lib/scene/render-grid-lines";
import { toRenderGridStep } from "@/core/render/lib/scene/render-grid-step";

/**
 * Length of the axis marker, in grid cells.
 */
const AXES_CELLS: number = 2;

/**
 * Creates the overlays the view options show: the grid with the extent, the axes and the sun marker.
 *
 * @param box - Extent of the level, or null while none is open.
 * @param options - Which overlays are shown.
 * @param config - Cells, colours and sizes.
 * @returns The overlays, in drawing order.
 */
export function toLevelFrameOverlays(
  box: Nullable<ILevelBox>,
  options: Pick<ILevelViewOptions, "isAxesVisible" | "isGridVisible" | "isSunMarked">,
  config: ILevelRenderConfig
): Array<RenderOverlay> {
  const overlays: Array<RenderOverlay> = [];

  if (box && options.isGridVisible) {
    overlays.push(toLevelGridOverlay(box, config));

    if (!box.isEmpty) {
      overlays.push(toLevelExtentGridOverlay(box, config), toLevelExtentBoxOverlay(box, config));
    }
  }

  if (box && options.isAxesVisible) {
    overlays.push(toLevelAxesOverlay(box, config));
  }

  if (options.isSunMarked) {
    overlays.push(toLevelSunOverlay(config));
  }

  return overlays;
}

/**
 * Creates the ground grid, centred on the origin and large enough to reach the level.
 *
 * It is depth tested, so the level's ground hides it.
 *
 * @param box - Extent of the level.
 * @param config - Cells and colours of the grid.
 * @returns The overlay.
 */
function toLevelGridOverlay(box: ILevelBox, config: ILevelRenderConfig): RenderOverlay {
  return toNativeLines(
    toRenderGridLines(toOriginReach(box), {
      cells: config.gridCells,
      color: config.gridColor,
      originColor: config.gridOriginColor,
      subdivision: config.gridSubdivision,
    }),
    true
  );
}

/**
 * Creates a grid over the level's footprint in the colour of the extent.
 *
 * @param box - Extent of the level.
 * @param config - Cells of the grid and colour of the extent.
 * @returns The overlay.
 */
function toLevelExtentGridOverlay(box: ILevelBox, config: ILevelRenderConfig): RenderOverlay {
  return toNativeLines(
    toRenderGridLines(toBoxReach(box), {
      cells: config.gridCells,
      center: toBoxFloor(box),
      color: config.boundsColor,
      originColor: config.boundsColor,
      subdivision: config.gridSubdivision,
    }),
    true
  );
}

/**
 * Creates the box around the level's extent.
 *
 * It is depth tested; otherwise its lines would cross every view from inside the level.
 *
 * @param box - Extent of the level.
 * @param config - Colour of the extent.
 * @returns The overlay.
 */
function toLevelExtentBoxOverlay(box: ILevelBox, config: ILevelRenderConfig): RenderOverlay {
  return toNativeLines(toRenderBoxLines(box.min, box.max, config.boundsColor), true);
}

/**
 * Creates the axis marker at the level's origin.
 *
 * It is drawn through the level, since the origin can lie under the terrain, as in marsh.
 *
 * @param box - Extent of the level, which sets the size of a grid cell.
 * @param config - Cells of the grid.
 * @returns The overlay.
 */
function toLevelAxesOverlay(box: ILevelBox, config: ILevelRenderConfig): RenderOverlay {
  const step: number = toRenderGridStep(toOriginReach(box) * 2, config.gridCells);

  return toNativeLines(toRenderAxesLines(step * AXES_CELLS), false);
}

/**
 * Creates the sun marker, a disc in the direction of the light that follows the camera.
 *
 * @param config - Colour and size of the marker.
 * @returns The overlay.
 */
function toLevelSunOverlay(config: ILevelRenderConfig): RenderOverlay {
  return { color: toRawColor(config.sunColor), kind: ERenderOverlay.SUN, size: config.sunSize };
}
