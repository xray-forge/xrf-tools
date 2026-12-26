import { AsyncState } from "@xrf/async";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { IconFrame } from "@/core/icons/components/IconFrame";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";

interface IIconPictureProps extends BaseComponentProps {
  backdrop: EPictureBackdrop;
  /** Width of the icon in inventory cells. */
  columns: number;
  rows: number;
  /** Pixels per side of a cell. */
  density: number;
  /** URL of the last drawn icon, with the state of drawing the next one. */
  picture: AsyncState<string>;
  /** Alternative text of the icon. */
  label: string;
  /** Content laid over the icon. */
  children?: ReactNode;
}

/**
 * Icon drawn from its model, dimmed while the next one is drawn, captioned with its pixel size or the failure.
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
