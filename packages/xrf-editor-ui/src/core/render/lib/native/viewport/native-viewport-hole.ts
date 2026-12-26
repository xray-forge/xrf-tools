import { RenderPageBackdrop } from "@xrf/ipc/types/xrf-renderer-contract";
import { ColorScheme, getGradientStops, IGradientStops, readColorScheme, watchColorScheme } from "@xrf/ui/theme";

import { readNativePageBackdrop } from "@/core/render/lib/native/contract/native-page-backdrop";
import { INativePagePlanes, readNativePagePlanes } from "@/core/render/lib/native/contract/native-page-planes";

/**
 * Inline background of an element, restored when the hole closes.
 */
interface IClearedBackground {
  element: HTMLElement;
  background: string;
}

/**
 * Hole through the page down to the window, which a native viewport is drawn into.
 *
 * The renderer paints every plane under the viewport in its own box, and the page clears their backgrounds.
 *
 * The planes are read at once, so the first layout has them. The backgrounds are cleared only when the hole opens,
 * after the renderer has drawn the window, which is black until then. The page is read again when the colour scheme
 * changes.
 */
export class NativeViewportHole {
  private readonly stopWatching: () => void;
  private readonly cleared: Array<IClearedBackground> = [];
  private page: INativePagePlanes;
  private stops: IGradientStops;
  private isOpen: boolean = false;

  public constructor(private readonly element: HTMLElement) {
    this.page = readNativePagePlanes(element);
    this.stops = getGradientStops(readColorScheme());
    this.stopWatching = watchColorScheme(this.onSchemeChange);
  }

  /**
   * Clears the planes' backgrounds, which the renderer now paints; later calls do nothing.
   */
  public open(): void {
    if (!this.isOpen) {
      this.isOpen = true;
      this.clear();
    }
  }

  public dispose(): void {
    this.stopWatching();
    this.restore();
  }

  /**
   * Returns the page's backdrop under the viewport in the current layout.
   *
   * @param scale - Device pixels per CSS pixel.
   */
  public getBackdrop(scale: number): RenderPageBackdrop {
    return readNativePageBackdrop(this.page, this.stops, scale);
  }

  private clear(): void {
    for (const { element } of this.page.planes) {
      this.cleared.push({ background: element.style.background, element });
      element.style.background = "transparent";
    }
  }

  private restore(): void {
    for (const { element, background } of this.cleared.splice(0).reverse()) {
      element.style.background = background;
    }
  }

  /** Restores the backgrounds to read the page again, before it paints, so no frame shows them. */
  private readonly onSchemeChange = (scheme: ColorScheme): void => {
    this.restore();
    this.page = readNativePagePlanes(this.element);
    this.stops = getGradientStops(scheme);

    if (this.isOpen) {
      this.clear();
    }
  };
}
