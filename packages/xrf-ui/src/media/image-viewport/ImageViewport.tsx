import {
  IPanZoomCamera,
  IPanZoomPoint,
  IPanZoomRect,
  IPanZoomSize,
  IPanZoomState,
  IPanZoomTransform,
  PAN_ZOOM_FIT,
  panBy,
  resolvePanZoomCamera,
  toContentPoint,
  toManualPanZoom,
  toPanZoomTransform,
  zoomAround,
  zoomByWheel,
} from "@xrf/math";
import { IElementSize, useElementSize } from "@xrf/react/element-size";
import { Maybe, Nullable } from "@xrf/types";
import {
  MouseEvent,
  ReactElement,
  ReactNode,
  RefCallback,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
  WheelEvent,
} from "react";

import { ViewportControls } from "#/media/viewport-controls";

import { toCheckerboardSizing } from "./media.styles";
import { PanZoomController } from "./pan-zoom-controller";

/**
 * Drag that claimed a press over the picture in place of a pan, called with points in content pixels.
 *
 * A release within the click slop cancels the drag and counts as a click.
 */
export interface IImageViewportDrag {
  move(point: IPanZoomPoint): void;
  end(point: IPanZoomPoint): void;
  /**
   * Also called on Escape and when the viewport unmounts during the drag.
   */
  cancel(): void;
}

/**
 * View state an overlay needs to draw over the picture.
 */
export interface IImageViewportView {
  controller: PanZoomController;
  /** Content size in content pixels. */
  content: IPanZoomSize;
  /** Viewport size in CSS pixels; zero until the pane is measured. */
  viewport: IPanZoomSize;
}

/**
 * Viewport size used until the pane is measured.
 */
const UNMEASURED: IPanZoomSize = { width: 0, height: 0 };

/**
 * Wheel deltas of one zoom step in and out; only the sign matters.
 */
const ZOOM_IN: number = -1;
const ZOOM_OUT: number = 1;

/**
 * Longest pointer travel between press and release that still counts as a click, in CSS pixels.
 */
const CLICK_SLOP: number = 4;

/**
 * Default for a viewport without holes, kept stable between renders.
 */
const NO_HOLES: ReadonlyArray<IPanZoomRect> = [];

interface IImageViewportProps {
  src: string;
  alt: string;
  /** Content width in pixels; the camera fits the content, and every point is in its pixels. */
  width: number;
  height: number;
  /**
   * Size the picture is laid out at from the content's corner, the content's own by default.
   *
   * Content the picture leaves uncovered shows the backdrop, and picture past the content is cut off.
   */
  imageWidth?: number;
  imageHeight?: number;
  /**
   * Camera to look through, shared by viewports that must show the same part of two pictures. The viewport creates its
   * own by default.
   */
  controller?: PanZoomController;
  /** Whether the zoom controls are drawn; turn them off for the second viewport of a pair. */
  hasControls?: boolean;
  /** Renders an overlay over the picture and under the controls; it takes no pointer events. */
  renderOverlay?: (view: IImageViewportView) => ReactNode;
  /** Called with the pointer's position in content pixels, or null when it leaves. */
  onContentPointerMove?: (point: Nullable<IPanZoomPoint>) => void;
  /** Called on a press and release without a pan, with the point in content pixels. */
  onContentClick?: (point: IPanZoomPoint) => void;
  /**
   * Called as the main button goes down, with the point in content pixels and the event for its modifier keys.
   *
   * A returned drag claims the press; null lets it pan.
   */
  onContentPress?: (point: IPanZoomPoint, event: MouseEvent<HTMLDivElement>) => Nullable<IImageViewportDrag>;
  /** Parts of the picture drawn as empty checkerboard, in content pixels. */
  holes?: ReadonlyArray<IPanZoomRect>;
  /** CSS cursor over the content, the viewport's own by default. */
  cursor?: string;
}

/**
 * Viewport that pans and zooms one image.
 */
export function ImageViewport({
  src,
  alt,
  width,
  height,
  imageWidth = width,
  imageHeight = height,
  controller: sharedController,
  hasControls = true,
  renderOverlay,
  onContentPointerMove,
  onContentClick,
  onContentPress,
  holes = NO_HOLES,
  cursor,
}: IImageViewportProps): ReactElement {
  const [viewportRef, measured]: [RefCallback<HTMLDivElement>, Nullable<IElementSize>] =
    useElementSize<HTMLDivElement>();

  const boxRef = useRef<Nullable<HTMLDivElement>>(null);
  const imageRef = useRef<Nullable<HTMLImageElement>>(null);
  const holesRef = useRef<Nullable<HTMLDivElement>>(null);
  const dragOriginRef = useRef<Nullable<IPanZoomPoint>>(null);
  /**
   * Distance the pointer has travelled since the press, which separates a pan from a click.
   */
  const dragDistanceRef = useRef<number>(0);
  /**
   * Cancels the claimed drag being followed, or null when there is none.
   */
  const abandonRef = useRef<Nullable<() => void>>(null);

  const [ownController] = useState<PanZoomController>(() => new PanZoomController());
  const controller: PanZoomController = sharedController ?? ownController;

  /**
   * Applies the camera to the picture and its holes by writing their styles directly, without a render.
   */
  const place = useCallback((): void => {
    const element: Nullable<HTMLImageElement> = imageRef.current;

    if (!element) {
      return;
    }

    const transform: IPanZoomTransform = toPanZoomTransform(
      controller.get(),
      { width, height },
      measured ?? UNMEASURED
    );

    const checkerboard = toCheckerboardSizing(transform.scale);
    const placed: string = `translate(${transform.offsetX}px, ${transform.offsetY}px) scale(${transform.scale})`;

    element.style.width = `${imageWidth}px`;
    element.style.height = `${imageHeight}px`;
    element.style.clipPath =
      imageWidth > width || imageHeight > height
        ? `inset(0 ${Math.max(0, imageWidth - width)}px ${Math.max(0, imageHeight - height)}px 0)`
        : "";
    element.style.transform = placed;
    element.style.backgroundSize = checkerboard.backgroundSize;
    element.style.backgroundPosition = checkerboard.backgroundPosition;

    if (holesRef.current) {
      holesRef.current.style.transform = placed;

      // Offsets each hole's checkerboard to line up with the picture's, which starts at the content's corner.
      holes.forEach((hole: IPanZoomRect, index: number) => {
        const board = toCheckerboardSizing(transform.scale, hole);
        const shown: Maybe<HTMLElement> = holesRef.current?.children[index] as Maybe<HTMLElement>;

        if (shown) {
          shown.style.backgroundSize = board.backgroundSize;
          shown.style.backgroundPosition = board.backgroundPosition;
        }
      });
    }

    // Uses nearest-neighbour filtering only above one screen pixel per texel. Texels are the picture's own, which are
    // finer than content pixels when it is laid out smaller than its natural size.
    const texelScale: number = element.naturalWidth > 0 ? imageWidth / element.naturalWidth : 1;

    element.style.imageRendering = transform.scale * texelScale > 1 ? "pixelated" : "auto";
  }, [controller, height, holes, imageHeight, imageWidth, measured, width]);

  const subscribe = useCallback((listener: () => void): (() => void) => controller.subscribe(listener), [controller]);

  // Reads the scale from the store, so a pan renders nothing and a zoom renders only the changed scale.
  const scale: number = useSyncExternalStore(
    subscribe,
    (): number => toPanZoomTransform(controller.get(), { width, height }, measured ?? UNMEASURED).scale
  );

  /**
   * Moves the camera from its currently resolved position, which turns a fitted view into a manual one.
   */
  const moveCamera = useCallback(
    (move: (camera: IPanZoomCamera) => IPanZoomCamera): void => {
      controller.set((current: IPanZoomState) =>
        toManualPanZoom(move(resolvePanZoomCamera(current, { width, height }, measured ?? UNMEASURED)))
      );
    },
    [controller, height, measured, width]
  );

  const onWheel = useCallback(
    (event: WheelEvent<HTMLDivElement>): void => {
      // Measured here, because the pointer's offset needs the current rect anyway.
      const bounds: DOMRect = event.currentTarget.getBoundingClientRect();
      const point: IPanZoomPoint = { x: event.clientX - bounds.left, y: event.clientY - bounds.top };

      moveCamera((camera: IPanZoomCamera) => zoomByWheel(camera, toContentPoint(camera, bounds, point), event.deltaY));
    },
    [moveCamera]
  );

  // A button zooms by one wheel step about the middle of the view instead of the pointer.
  const onZoomIn = useCallback(
    (): void => moveCamera((camera: IPanZoomCamera) => zoomByWheel(camera, camera.center, ZOOM_IN)),
    [moveCamera]
  );

  const onZoomOut = useCallback(
    (): void => moveCamera((camera: IPanZoomCamera) => zoomByWheel(camera, camera.center, ZOOM_OUT)),
    [moveCamera]
  );

  const onActualSize = useCallback(
    (): void => moveCamera((camera: IPanZoomCamera) => zoomAround(camera, camera.center, 1)),
    [moveCamera]
  );

  const onFit = useCallback((): void => controller.set(PAN_ZOOM_FIT), [controller]);

  /**
   * Converts a pointer event's position to content pixels.
   */
  const toEventContentPoint = useCallback(
    (event: { clientX: number; clientY: number }): IPanZoomPoint => {
      const bounds: DOMRect = (boxRef.current as HTMLDivElement).getBoundingClientRect();
      const camera: IPanZoomCamera = resolvePanZoomCamera(controller.get(), { width, height }, measured ?? UNMEASURED);

      return toContentPoint(camera, bounds, { x: event.clientX - bounds.left, y: event.clientY - bounds.top });
    },
    [controller, height, measured, width]
  );

  const setBox = useCallback(
    (element: Nullable<HTMLDivElement>): void => {
      boxRef.current = element;
      viewportRef(element);
    },
    [viewportRef]
  );

  /**
   * Follows a claimed drag on the window, so it continues past the viewport's edges until the button is released.
   */
  const follow = useCallback(
    (drag: IImageViewportDrag, origin: IPanZoomPoint): void => {
      let travelled: number = 0;

      function onMove(event: globalThis.MouseEvent): void {
        travelled = Math.max(travelled, Math.abs(event.clientX - origin.x) + Math.abs(event.clientY - origin.y));
        drag.move(toEventContentPoint(event));
      }

      function onUp(event: globalThis.MouseEvent): void {
        stop();

        if (travelled > CLICK_SLOP) {
          drag.end(toEventContentPoint(event));
        } else {
          drag.cancel();
          onContentClick?.(toEventContentPoint(event));
        }
      }

      function onKey(event: KeyboardEvent): void {
        if (event.key === "Escape") {
          event.stopPropagation();
          abandon();
        }
      }

      function abandon(): void {
        stop();
        drag.cancel();
      }

      function stop(): void {
        abandonRef.current = null;
        window.removeEventListener("mousemove", onMove);
        window.removeEventListener("mouseup", onUp);
        window.removeEventListener("keydown", onKey, true);
      }

      abandonRef.current = abandon;
      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
      window.addEventListener("keydown", onKey, true);
    },
    [onContentClick, toEventContentPoint]
  );

  const onMouseDown = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      const origin: IPanZoomPoint = { x: event.clientX, y: event.clientY };
      const drag: Nullable<IImageViewportDrag> =
        event.button === 0 ? (onContentPress?.(toEventContentPoint(event), event) ?? null) : null;

      if (drag) {
        event.preventDefault();
        follow(drag, origin);

        return;
      }

      dragOriginRef.current = origin;
      dragDistanceRef.current = 0;
    },
    [follow, onContentPress, toEventContentPoint]
  );

  const onMouseMove = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      onContentPointerMove?.(toEventContentPoint(event));

      const origin: Nullable<IPanZoomPoint> = dragOriginRef.current;

      if (!origin) {
        return;
      }

      const deltaX: number = event.clientX - origin.x;
      const deltaY: number = event.clientY - origin.y;

      dragOriginRef.current = { x: event.clientX, y: event.clientY };
      dragDistanceRef.current += Math.abs(deltaX) + Math.abs(deltaY);

      moveCamera((camera: IPanZoomCamera) => panBy(camera, deltaX, deltaY));
    },
    [moveCamera, onContentPointerMove, toEventContentPoint]
  );

  const onMouseUp = useCallback(
    (event: MouseEvent<HTMLDivElement>): void => {
      const wasDragging: boolean = dragOriginRef.current !== null;

      dragOriginRef.current = null;

      if (wasDragging && dragDistanceRef.current <= CLICK_SLOP) {
        onContentClick?.(toEventContentPoint(event));
      }
    },
    [onContentClick, toEventContentPoint]
  );

  const onMouseLeave = useCallback((): void => {
    dragOriginRef.current = null;
    onContentPointerMove?.(null);
  }, [onContentPointerMove]);

  useLayoutEffect(() => {
    place();

    return controller.subscribe(place);
  }, [controller, place]);

  // Cancels a drag still followed at unmount, which removes its window listeners.
  useEffect(() => () => abandonRef.current?.(), []);

  // A new picture opens fitted, unless the camera is shared; then its owner resets it.
  useEffect(() => {
    if (!sharedController) {
      ownController.set(PAN_ZOOM_FIT);
    }
  }, [ownController, sharedController, src]);

  return (
    <div className={"relative flex min-h-0 min-w-0 grow flex-col"}>
      <div
        ref={setBox}
        className={"relative min-h-0 grow overflow-hidden bg-viewport-backdrop active:cursor-grabbing"}
        style={cursor ? { cursor } : undefined}
        onWheel={onWheel}
        onMouseDown={onMouseDown}
        onMouseMove={onMouseMove}
        onMouseUp={onMouseUp}
        onMouseLeave={onMouseLeave}
      >
        <img
          ref={imageRef}
          className={"absolute top-0 left-0 max-w-none origin-top-left checkerboard will-change-transform select-none"}
          alt={alt}
          src={src}
          draggable={false}
          onLoad={place}
        />

        {holes.length > 0 ? (
          <div
            ref={holesRef}
            className={"pointer-events-none absolute top-0 left-0 origin-top-left will-change-transform"}
            style={{ height, width }}
          >
            {holes.map((hole: IPanZoomRect, index: number) => (
              <div
                // Keyed by index like the checkerboards, since two holes may cover the same area.
                key={index}
                className={"absolute checkerboard"}
                style={{ height: hole.height, left: hole.x, top: hole.y, width: hole.width }}
              />
            ))}
          </div>
        ) : null}

        {renderOverlay ? (
          <div className={"absolute inset-0"} style={{ pointerEvents: "none" }}>
            {renderOverlay({ content: { width, height }, controller, viewport: measured ?? UNMEASURED })}
          </div>
        ) : null}
      </div>

      {hasControls ? (
        <ViewportControls zoom={{ scale, onActualSize }} onZoomIn={onZoomIn} onZoomOut={onZoomOut} onReset={onFit} />
      ) : null}
    </div>
  );
}
