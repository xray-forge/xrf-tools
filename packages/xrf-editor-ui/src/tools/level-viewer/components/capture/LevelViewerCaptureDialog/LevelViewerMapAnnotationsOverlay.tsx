import { IPanZoomTransform, toPanZoomTransform } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { IImageViewportView } from "@xrf/ui/media/image-viewport";
import { ReactElement, useLayoutEffect, useRef } from "react";

interface ILevelViewerMapAnnotationsOverlayProps {
  view: IImageViewportView;
  /** Object URL of the annotations' SVG. */
  url: string;
}

/**
 * Annotations drawn over a level map, following its pan and zoom.
 */
export function LevelViewerMapAnnotationsOverlay({ view, url }: ILevelViewerMapAnnotationsOverlayProps): ReactElement {
  const imageRef = useRef<HTMLImageElement>(null);
  const { controller, content, viewport } = view;
  // The viewport passes a new size object each render, so effects depend on its numbers.
  const { width, height } = content;
  const { width: viewportWidth, height: viewportHeight } = viewport;

  useLayoutEffect(() => {
    function place(): void {
      const element: Nullable<HTMLImageElement> = imageRef.current;

      if (!element) {
        return;
      }

      const transform: IPanZoomTransform = toPanZoomTransform(
        controller.get(),
        { width, height },
        { width: viewportWidth, height: viewportHeight }
      );

      element.style.width = `${width}px`;
      element.style.height = `${height}px`;
      element.style.transform = `translate(${transform.offsetX}px, ${transform.offsetY}px) scale(${transform.scale})`;
    }

    place();

    return controller.subscribe(place);
  }, [controller, height, viewportHeight, viewportWidth, width]);

  return (
    <img
      ref={imageRef}
      className={"absolute top-0 left-0 max-w-none origin-top-left will-change-transform select-none"}
      alt={"Annotations"}
      src={url}
      draggable={false}
    />
  );
}
