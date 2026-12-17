import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { PointerEvent, ReactElement, useCallback, useRef } from "react";

import { dragVisualIconLight, dragVisualIconTurn } from "@/tools/visuals-explorer/lib/icon/visual-icon-drag";
import { IVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";

/** A drag under way: where it began, what it began with, and whether it moves the light rather than the model. */
interface IIconDrag {
  x: number;
  y: number;
  from: IVisualIconSettings;
  isLight: boolean;
}

/**
 * Covers the viewport while it shows an icon: a drag turns the model, and with Shift moves the key light over it.
 */
export function VisualIconDragArea({
  "data-testid": dataTestId = "visual-icon-drag-area",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const iconService: VisualIconService = useInjection(VisualIconService);

  const dragRef = useRef<Nullable<IIconDrag>>(null);

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLDivElement>): void => {
      if (event.button !== 0) {
        return;
      }

      dragRef.current = {
        from: iconService.settings,
        isLight: event.shiftKey,
        x: event.clientX,
        y: event.clientY,
      };
      event.currentTarget.setPointerCapture(event.pointerId);
    },
    [iconService]
  );

  const onPointerMove = useCallback(
    (event: PointerEvent<HTMLDivElement>): void => {
      const drag: Nullable<IIconDrag> = dragRef.current;

      if (!drag) {
        return;
      }

      const x: number = event.clientX - drag.x;
      const y: number = event.clientY - drag.y;
      const { look } = drag.from;

      iconService.setSettings(
        drag.isLight
          ? { ...drag.from, look: { ...look, key: dragVisualIconLight(look.key, x, y) } }
          : { ...drag.from, ...dragVisualIconTurn(drag.from, x, y) }
      );
    },
    [iconService]
  );

  // Letting go, a cancel and a lost capture all end in this one.
  const onLostPointerCapture = useCallback((): void => {
    dragRef.current = null;
  }, []);

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("absolute inset-0 cursor-grab touch-none select-none active:cursor-grabbing", className)}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onLostPointerCapture={onLostPointerCapture}
    />
  );
}
