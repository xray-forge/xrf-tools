import { Nullable } from "@xrf/types";
import { RefCallback, useLayoutEffect, useState } from "react";

/**
 * Inner size of an element in CSS pixels, padding included, without its border and scrollbars.
 */
export interface IElementSize {
  width: number;
  height: number;
}

/**
 * Tracks the size of an element.
 *
 * A zero width or height, as of a hidden element, is ignored and the last size stays.
 *
 * @returns A ref for the element, and its size, or null until it is measured.
 */
export function useElementSize<T extends HTMLElement>(): [RefCallback<T>, Nullable<IElementSize>] {
  const [element, setElement] = useState<Nullable<T>>(null);
  const [size, setSize] = useState<Nullable<IElementSize>>(null);

  useLayoutEffect(() => {
    if (!element) {
      return;
    }

    const observed: T = element;

    function measure(): void {
      const next: IElementSize = { width: observed.clientWidth, height: observed.clientHeight };

      if (!next.width || !next.height) {
        return;
      }

      // A `ResizeObserver` also fires for an unchanged size, and a new object would re-render every reader.
      setSize((current: Nullable<IElementSize>) =>
        current && current.width === next.width && current.height === next.height ? current : next
      );
    }

    measure();

    const observer: ResizeObserver = new ResizeObserver(measure);

    observer.observe(observed);

    return () => observer.disconnect();
  }, [element]);

  return [setElement, size];
}
