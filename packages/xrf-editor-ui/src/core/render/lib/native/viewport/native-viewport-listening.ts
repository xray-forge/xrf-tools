import { Nullable } from "@xrf/types";

import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";

/**
 * Active viewport of the window, whose scene is heard, or null when none is attached.
 */
let active: Nullable<NativeViewport> = null;

/**
 * Attached viewports of the window, in the order they attached.
 */
const attached: Array<NativeViewport> = [];

/**
 * Whether the window's focus event is subscribed.
 */
let isFollowingFocus: boolean = false;

/**
 * Listens to the active viewport again when the window takes the focus; the editor plays only the focused window's.
 */
function onWindowFocus(): void {
  active?.listen();
}

/**
 * Makes a viewport active and listens to its scene.
 */
function activate(viewport: NativeViewport): void {
  active = viewport;
  viewport.listen();
}

/**
 * Listens to a viewport's scene while the viewport is the active one of the focused window.
 *
 * A viewport becomes active when pressed in, or when it attaches while none is active. When the active one is released,
 * the latest attached takes over.
 *
 * @param viewport - Viewport just attached.
 * @param container - Element of the viewport, whose presses make it active.
 * @returns Stops following the viewport.
 */
export function followListening(viewport: NativeViewport, container: HTMLElement): () => void {
  function onPress(): void {
    activate(viewport);
  }

  if (!isFollowingFocus) {
    isFollowingFocus = true;
    window.addEventListener("focus", onWindowFocus);
  }

  attached.push(viewport);

  if (!active) {
    activate(viewport);
  }

  container.addEventListener("pointerdown", onPress);

  return () => {
    container.removeEventListener("pointerdown", onPress);
    attached.splice(attached.indexOf(viewport), 1);

    if (active === viewport) {
      const next: Nullable<NativeViewport> = attached.at(-1) ?? null;

      active = null;

      if (next) {
        activate(next);
      }
    }
  };
}
