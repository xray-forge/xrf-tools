import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { Optional } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, ReactNode } from "react";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";

/**
 * Greatest height an icon is shown at, in CSS pixels, which leaves room for the settings below it.
 */
const MOST_HEIGHT: number = 200;

interface IIconFrameProps extends BaseComponentProps {
  backdrop: EPictureBackdrop;
  /** Width of the icon in inventory cells. */
  columns: number;
  rows: number;
  caption: string;
  /** Whether the caption is an error message. */
  isFailed?: boolean;
  children?: ReactNode;
}

/**
 * Frame of an icon with its caption, at inventory size or smaller when the icon is too tall.
 */
export function IconFrame({
  "data-testid": dataTestId = "icon-frame",
  id,
  className,
  backdrop,
  columns,
  rows,
  caption,
  isFailed = false,
  children,
}: IIconFrameProps): ReactElement {
  const color: Optional<string> =
    backdrop === EPictureBackdrop.CHECKERBOARD ? undefined : PICTURE_BACKDROP_COLORS[backdrop];
  const width: number = columns * Math.min(VANILLA_ICON_CELL_SIZE, MOST_HEIGHT / rows);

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
