import { INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";
import { Optional } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, ReactNode } from "react";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";

/** Css pixels an icon is shown high at most, so the settings under it keep their room. */
const MOST_HEIGHT: number = 200;

interface IVisualIconFrameProps extends BaseComponentProps {
  backdrop: EPictureBackdrop;
  /** The icon's size in inventory cells. */
  columns: number;
  rows: number;
  caption: string;
  /** Whether the caption says what went wrong. */
  isFailed?: boolean;
  children?: ReactNode;
}

/**
 * Where an icon is shown: at the size the inventory shows it, or smaller for one taller than its panel has room for.
 */
export function VisualIconFrame({
  "data-testid": dataTestId = "visual-icon-frame",
  id,
  className,
  backdrop,
  columns,
  rows,
  caption,
  isFailed = false,
  children,
}: IVisualIconFrameProps): ReactElement {
  const color: Optional<string> =
    backdrop === EPictureBackdrop.CHECKERBOARD ? undefined : PICTURE_BACKDROP_COLORS[backdrop];
  const width: number = columns * Math.min(INVENTORY_ICON_GRID_SQUARE_BASE, MOST_HEIGHT / rows);

  return (
    <div data-testid={dataTestId} id={id} className={cn("max-w-full", className)} style={{ width }}>
      <div
        className={cn("rounded-control border border-solid border-divider", color ? null : "checkerboard")}
        style={{ aspectRatio: `${columns} / ${rows}`, backgroundColor: color }}
      >
        {children}
      </div>

      <Typography
        className={cn("mt-1 block wrap-anywhere", isFailed ? "text-error" : "text-text-secondary")}
        variant={"caption"}
      >
        {caption}
      </Typography>
    </div>
  );
}
