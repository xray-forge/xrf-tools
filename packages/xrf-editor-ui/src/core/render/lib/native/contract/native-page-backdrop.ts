import { RenderPageBackdrop, RenderPagePlane } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { IGradientStops } from "@xrf/ui/theme";

import {
  INativePageClip,
  INativePagePlane,
  INativePagePlanes,
} from "@/core/render/lib/native/contract/native-page-planes";
import { toNativeRect } from "@/core/render/lib/native/contract/native-rect";
import {
  getSharedCorners,
  ICssBox,
  ICssCorners,
  intersectBoxes,
  isCovering,
  maxCorners,
  toPaddingBox,
} from "@/lib/dom/css-box";

/**
 * Padding box of a clip in the current layout, with its corner radii.
 */
interface IShownClip {
  box: ICssBox;
  radii: ICssCorners;
}

/**
 * Plane in the current layout.
 */
interface IShownPlane {
  plane: INativePagePlane;
  /** Border box, which a gradient that is not fixed covers. */
  own: ICssBox;
  /** Part of the border box its clips leave visible. */
  box: ICssBox;
  /** Corner radii, including a clip's where the plane fills its rounded corner. */
  radii: ICssCorners;
}

/**
 * Measures the page's backdrop under a viewport in the current layout.
 *
 * The planes start from the innermost one that covers the page, which the renderer fills the window with.
 *
 * @param page - Planes and clips under the viewport.
 * @param stops - Theme's gradient in the current colour scheme.
 * @param scale - Device pixels per CSS pixel.
 * @returns Visible planes, outermost first, and the gradient over the box of the innermost gradient plane.
 */
export function readNativePageBackdrop(
  page: INativePagePlanes,
  stops: IGradientStops,
  scale: number
): RenderPageBackdrop {
  const view: ICssBox = readViewBox();
  // Planes share their clips, so each clip is measured once.
  const clips: Map<INativePageClip, IShownClip> = new Map(
    page.clips.map((clip: INativePageClip) => [clip, measureClip(clip)])
  );
  const shown: Array<IShownPlane> = page.planes.map((plane: INativePagePlane) => measurePlane(plane, clips));
  const drawn: Array<IShownPlane> = shown.slice(findBase(shown, view));
  const gradientPlane: Nullable<IShownPlane> = drawn.filter((it: IShownPlane) => it.plane.hasGradient).pop() ?? null;

  return {
    planes: drawn.map((it: IShownPlane) => toRenderPlane(it, scale)),
    gradient: gradientPlane
      ? {
          angle: stops.angle,
          from: stops.first,
          rect: toNativeRect(gradientPlane.plane.isGradientFixed ? view : gradientPlane.own, scale),
          to: stops.last,
        }
      : null,
  };
}

/**
 * Finds the innermost plane that covers the page and hides those outside it, or the outermost when none does.
 */
function findBase(shown: Array<IShownPlane>, view: ICssBox): number {
  for (let index: number = shown.length - 1; index > 0; index -= 1) {
    if (isCovering(shown[index].box, view)) {
      return index;
    }
  }

  return 0;
}

function measureClip(clip: INativePageClip): IShownClip {
  return { box: toPaddingBox(clip.element.getBoundingClientRect(), clip.borders), radii: clip.radii };
}

/**
 * Cuts a plane to its clips and rounds the corners it shares with a rounded clip.
 */
function measurePlane(plane: INativePagePlane, measured: Map<INativePageClip, IShownClip>): IShownPlane {
  const own: ICssBox = plane.element.getBoundingClientRect();
  // Every clip of a plane is also in `page.clips`, so it is measured.
  const clips: Array<IShownClip> = plane.clips.map((clip: INativePageClip) => measured.get(clip)!);
  const box: ICssBox = clips.reduce((it: ICssBox, clip: IShownClip) => intersectBoxes(it, clip.box), own);
  const radii: ICssCorners = clips.reduce(
    (it: ICssCorners, clip: IShownClip) => maxCorners(it, getSharedCorners(box, clip.box, clip.radii)),
    plane.radii
  );

  return { box, own, plane, radii };
}

/**
 * Returns the page's viewport, which a fixed background covers.
 */
function readViewBox(): ICssBox {
  const { clientHeight, clientWidth } = document.documentElement;

  return { bottom: clientHeight, left: 0, right: clientWidth, top: 0 };
}

function toRenderPlane({ plane, box, radii }: IShownPlane, scale: number): RenderPagePlane {
  return {
    color: plane.color,
    hasGradient: plane.hasGradient,
    radii: [radii.topLeft * scale, radii.topRight * scale, radii.bottomRight * scale, radii.bottomLeft * scale],
    rect: toNativeRect(box, scale),
  };
}
