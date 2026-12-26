import { RenderColor } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import {
  ICssCorners,
  ICssEdges,
  isClipping,
  readBorderRadii,
  readBorderWidths,
  toPaddingRadii,
} from "@/lib/dom/css-box";

/**
 * Ancestor that clips its content to its padding box.
 */
export interface INativePageClip {
  element: HTMLElement;
  borders: ICssEdges;
  /** Corner radii of the padding box. */
  radii: ICssCorners;
}

/**
 * Element with a background under a viewport, which the renderer paints instead.
 */
export interface INativePagePlane {
  element: HTMLElement;
  /** Background colour, or the colour outside it for an element that paints only an image. */
  color: RenderColor;
  /** Whether it paints the theme's gradient. */
  hasGradient: boolean;
  /** Whether the gradient covers the page's viewport (`background-attachment: fixed`) rather than the element's box. */
  isGradientFixed: boolean;
  radii: ICssCorners;
  /** Ancestors that clip it, outermost first. */
  clips: ReadonlyArray<INativePageClip>;
}

/**
 * Planes painted under a viewport, and the ancestors that clip them, both outermost first.
 */
export interface INativePagePlanes {
  planes: ReadonlyArray<INativePagePlane>;
  clips: ReadonlyArray<INativePageClip>;
}

/**
 * Reads the painted planes of a viewport's element and its ancestors from their computed styles.
 *
 * An element that paints only an image takes the nearest colour outside it, or black when there is none.
 *
 * @param element - Element of the viewport.
 */
export function readNativePagePlanes(element: HTMLElement): INativePagePlanes {
  const planes: Array<INativePagePlane> = [];
  const clips: Array<INativePageClip> = [];
  let outer: RenderColor = { b: 0, g: 0, r: 0 };

  for (const it of listAncestry(element).reverse()) {
    const style: CSSStyleDeclaration = getComputedStyle(it);
    const color: Nullable<RenderColor> = toOpaqueColor(style.backgroundColor);
    const hasGradient: boolean = isPaintedImage(style.backgroundImage);

    if (color || hasGradient) {
      outer = color ?? outer;
      planes.push({
        clips: [...clips],
        color: outer,
        element: it,
        isGradientFixed: style.backgroundAttachment === "fixed",
        hasGradient,
        radii: readBorderRadii(style),
      });
    }

    // An element clips its content, not its own background.
    if (isClipping(style)) {
      const borders: ICssEdges = readBorderWidths(style);

      clips.push({ borders, element: it, radii: toPaddingRadii(readBorderRadii(style), borders) });
    }
  }

  return { clips, planes };
}

/**
 * Parses a computed colour, `rgb(...)` or `rgba(...)`, and drops its alpha.
 *
 * @returns The colour, or null for a transparent one or another format.
 */
export function toOpaqueColor(css: string): Nullable<RenderColor> {
  const channels: Nullable<RegExpMatchArray> = css.match(/rgba?\(([^)]+)\)/);

  if (!channels) {
    return null;
  }

  const [r = 0, g = 0, b = 0, a = 1] = channels[1]
    .split(/[\s,/]+/)
    .filter(Boolean)
    .map((part: string) => Number.parseFloat(part));

  return a > 0 ? { b: Math.round(b), g: Math.round(g), r: Math.round(r) } : null;
}

/**
 * Lists the element and its ancestors, nearest first.
 */
function listAncestry(element: HTMLElement): Array<HTMLElement> {
  const ancestry: Array<HTMLElement> = [];

  for (let it: Nullable<HTMLElement> = element; it; it = it.parentElement) {
    ancestry.push(it);
  }

  return ancestry;
}

/**
 * Returns whether a computed `background-image` paints anything; an empty value counts as `none`.
 */
function isPaintedImage(image: string): boolean {
  return image !== "" && image !== "none";
}
