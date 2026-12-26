import { cn } from "@xrf/ui/theme";
import { PointerEvent, ReactElement, useCallback, useRef } from "react";

import { TShellPanelSide } from "@/core/shell/panels/shell-panel";

interface IPanelResizerProps {
  side: TShellPanelSide;
  width: number;
  onResize: (width: number) => void;
}

/**
 * Handle that resizes a docked panel, laid over the panel's border so it takes no width.
 *
 * Pointer capture keeps the drag going when the cursor leaves the handle.
 */
export function PanelResizer({ side, width, onResize }: IPanelResizerProps): ReactElement {
  const origin = useRef<{ x: number; width: number }>({ x: 0, width });

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLDivElement>) => {
      origin.current = { x: event.clientX, width };
      event.currentTarget.setPointerCapture(event.pointerId);
    },
    [width]
  );

  const onPointerMove = useCallback(
    (event: PointerEvent<HTMLDivElement>) => {
      if (!event.currentTarget.hasPointerCapture(event.pointerId)) {
        return;
      }

      // The left panel grows as the cursor moves right, the right panel as it moves left.
      const delta: number = (event.clientX - origin.current.x) * (side === "left" ? 1 : -1);

      onResize(origin.current.width + delta);
    },
    [onResize, side]
  );

  return (
    <div
      aria-hidden={true}
      className={cn(
        "absolute top-0 bottom-0 z-2 w-1.75 cursor-col-resize",
        "after:absolute after:inset-y-0 after:left-0.75 after:w-px after:bg-transparent hover:after:bg-primary",
        side === "left" ? "-right-0.75" : "-left-0.75"
      )}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
    />
  );
}
