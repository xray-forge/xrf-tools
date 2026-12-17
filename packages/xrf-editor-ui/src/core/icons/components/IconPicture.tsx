import { AsyncState } from "@xrf/async";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { IconFrame } from "@/core/icons/components/IconFrame";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";

interface IIconPictureProps extends BaseComponentProps {
  backdrop: EPictureBackdrop;
  /** The icon's size in inventory cells. */
  columns: number;
  rows: number;
  /** Pixels a cell is drawn with on each side. */
  density: number;
  /** The icon's URL as last drawn, with what became of drawing the next one. */
  picture: AsyncState<string>;
  /** What the icon shows, for assistive technology. */
  label: string;
  /** What lies over the icon. */
  children?: ReactNode;
}

/**
 * An icon drawn from its model, dimmed while the next one is drawn, and its size in pixels or why it was not drawn.
 */
export function IconPicture({
  "data-testid": dataTestId = "icon-picture",
  id,
  className,
  backdrop,
  columns,
  rows,
  density,
  picture,
  label,
  children,
}: IIconPictureProps): ReactElement {
  const { error, isLoading, value } = picture;

  return (
    <IconFrame
      data-testid={dataTestId}
      id={id}
      className={className}
      backdrop={backdrop}
      columns={columns}
      rows={rows}
      caption={error ? error.message : `${columns * density} × ${rows * density} pixels`}
      isFailed={error !== null}
    >
      {value ? (
        <img
          className={cn("block size-full object-contain", isLoading ? "opacity-60" : null)}
          src={value}
          alt={label}
        />
      ) : null}

      {children}
    </IconFrame>
  );
}
