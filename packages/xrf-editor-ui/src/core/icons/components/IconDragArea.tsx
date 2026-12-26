import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { PointerEvent, ReactElement, useCallback, useRef } from "react";

import { dragIconLight, dragIconTurn } from "@/core/icons/lib/icon-drag";
import { IIconSettings } from "@/core/icons/lib/icon-settings";

/**
 * Drag in progress: its start point, the settings it began with, and whether it moves the light or the model.
 */
interface IIconDrag {
  x: number;
  y: number;
  from: IIconSettings;
  isLight: boolean;
}

interface IIconDragAreaProps extends BaseComponentProps {
  settings: IIconSettings;
  /** Receives the settings a drag changes. */
  onChange: (change: Partial<IIconSettings>) => void;
}

/**
 * Drag surface over an icon: a drag turns the model, and a Shift drag moves the key light.
 */
export function IconDragArea({
  "data-testid": dataTestId = "icon-drag-area",
  id,
  className,
  settings,
  onChange,
}: IIconDragAreaProps): ReactElement {
  const dragRef = useRef<Nullable<IIconDrag>>(null);

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLDivElement>): void => {
      if (event.button !== 0) {
        return;
      }

      dragRef.current = {
        from: settings,
        isLight: event.shiftKey,
        x: event.clientX,
        y: event.clientY,
      };
      event.currentTarget.setPointerCapture(event.pointerId);
    },
    [settings]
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

      onChange(
        drag.isLight ? { look: { ...look, key: dragIconLight(look.key, x, y) } } : dragIconTurn(drag.from, x, y)
      );
    },
    [onChange]
  );

  // A release, a cancel and a lost capture all end here.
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
