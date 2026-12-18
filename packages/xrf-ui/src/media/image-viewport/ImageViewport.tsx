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
 * A drag a press over the picture was claimed for, in place of a pan. Told in content pixels; a release within the click
 * slop cancels it and is a click.
 */
export interface IImageViewportDrag {
  move(point: IPanZoomPoint): void;
  end(point: IPanZoomPoint): void;
  /** Also told as Escape is pressed while it lasts. */
  cancel(): void;
}

/** What an overlay needs to draw itself over the picture. */
export interface IImageViewportView {
  controller: PanZoomController;
  /** Content size in its own pixels. */
  content: IPanZoomSize;
  /** Viewport size in viewport pixels; zero on both axes until the pane has been measured. */
  viewport: IPanZoomSize;
}

/** Stands in for the viewport until it has been measured, when there is nowhere to place anything anyway. */
const UNMEASURED: IPanZoomSize = { width: 0, height: 0 };

/** One wheel notch, as the direction the wheel reports it in. */
const ZOOM_IN: number = -1;
const ZOOM_OUT: number = 1;

/** How far the pointer may travel between press and release and still be a click. */
const CLICK_SLOP: number = 4;

/** What a viewport shows no hole in. */
const NO_HOLES: ReadonlyArray<IPanZoomRect> = [];

interface IImageViewportProps {
  src: string;
  alt: string;
  /** The content's size, which the camera fits and every point is counted in. */
  width: number;
  height: number;
  /**
   * The size the picture is laid at from the content's corner; the content's own without it. Content it leaves
   * uncovered shows the backdrop, and picture past the content is cut off.
   */
  imageWidth?: number;
  imageHeight?: number;
  /**
   * The camera to look through, for two viewports that must show the same part of two pictures. A viewport given none
   * keeps one of its own.
   */
  controller?: PanZoomController;
  /** Whether this viewport draws the zoom controls. Off for the second of a pair, which the first one moves. */
  hasControls?: boolean;
  /** Drawn over the picture and under the controls, taking no pointer events of its own. */
  renderOverlay?: (view: IImageViewportView) => ReactNode;
  /** Where the pointer is over the content, in content pixels, or null once it leaves. */
  onContentPointerMove?: (point: Nullable<IPanZoomPoint>) => void;
  /** A press and release that did not pan, in content pixels. */
  onContentClick?: (point: IPanZoomPoint) => void;
  /**
   * Asked as the main button goes down over the content, in content pixels, with the event telling the keys held: a
   * drag claims the press, none pans.
   */
  onContentPress?: (point: IPanZoomPoint, event: MouseEvent<HTMLDivElement>) => Nullable<IImageViewportDrag>;
  /** Parts of the picture shown empty, as the backdrop shows where it is transparent, in content pixels. */
  holes?: ReadonlyArray<IPanZoomRect>;
  /** The pointer over the content; the viewport's own without it. */
  cursor?: string;
}

/**
 * Pannable, zoomable viewport for a single image.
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
  /** How far the pointer has travelled since it went down, so a pan is not also a click. */
  const dragDistanceRef = useRef<number>(0);
  /** Cancels the claimed drag the window follows, or null while none is followed. */
  const abandonRef = useRef<Nullable<() => void>>(null);

  const [ownController] = useState<PanZoomController>(() => new PanZoomController());
  const controller: PanZoomController = sharedController ?? ownController;

  /** Puts the picture where the camera looks, which is everything a pan has to do. */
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

      // Each lines its board up with the picture's, which starts at the content's corner rather than the hole's.
      holes.forEach((hole: IPanZoomRect, index: number) => {
        const board = toCheckerboardSizing(transform.scale, hole);
        const shown: Maybe<HTMLElement> = holesRef.current?.children[index] as Maybe<HTMLElement>;

        if (shown) {
          shown.style.backgroundSize = board.backgroundSize;
          shown.style.backgroundPosition = board.backgroundPosition;
        }
      });
    }

    // Nearest neighbour only above one to one, where the texels themselves are what is being looked at. Counted in the
    // picture's own texels, which are finer than the content where that is laid out smaller than it.
    const texelScale: number = element.naturalWidth > 0 ? imageWidth / element.naturalWidth : 1;

    element.style.imageRendering = transform.scale * texelScale > 1 ? "pixelated" : "auto";
  }, [controller, height, holes, imageHeight, imageWidth, measured, width]);

  const subscribe = useCallback((listener: () => void): (() => void) => controller.subscribe(listener), [controller]);

  // Read rather than held in state: a pan leaves the magnification alone and so renders nothing at all, and a zoom
  // changes one number and renders the bar that shows it.
  const scale: number = useSyncExternalStore(
    subscribe,
    (): number => toPanZoomTransform(controller.get(), { width, height }, measured ?? UNMEASURED).scale
  );

  /** Moves whichever camera the current state resolves to, and leaves the viewport looking through the result. */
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
      // Measured here rather than read from the observer, because the rect is needed for the pointer's offset anyway
      // and answers both questions from one layout.
      const bounds: DOMRect = event.currentTarget.getBoundingClientRect();
      const point: IPanZoomPoint = { x: event.clientX - bounds.left, y: event.clientY - bounds.top };

      moveCamera((camera: IPanZoomCamera) => zoomByWheel(camera, toContentPoint(camera, bounds, point), event.deltaY));
    },
    [moveCamera]
  );

  // A button steps by exactly what a notch does, about the middle of what is on screen rather than the pointer.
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

  /** The content-space point under a pointer, which is what every caller outside this component wants. */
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

  /** Follows a claimed drag through the window, so it lasts past the viewport's edges until the button is let go. */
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

  // A drag still followed when the viewport goes is cancelled, so the window keeps no listener of a gone picture.
  useEffect(() => () => abandonRef.current?.(), []);

  // A picture this viewport places itself opens fitted, rather than inheriting the last one's camera and opening
  // somewhere off screen. A shared camera is reset by whoever owns it, since it outlives either picture on it.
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
                // Placed by index, as the boards are; two holes may share their cells.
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
