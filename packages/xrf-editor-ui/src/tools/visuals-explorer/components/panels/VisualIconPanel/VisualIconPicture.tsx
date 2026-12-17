import { useInjection } from "@wirestate/react";
import { INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";
import { IVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";

/** Css pixels the picture is shown high at most, so the settings under it keep their room. */
const MOST_HEIGHT: number = 200;

/**
 * The icon as last taken, at the size the inventory shows it, or smaller for one taller than its panel has room for.
 */
export function VisualIconPicture({
  "data-testid": dataTestId = "visual-icon-picture",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const iconService: VisualIconService = useInjection(VisualIconService);

  const { backdrop } = iconService;
  const { columns, density, rows }: IVisualIconSettings = iconService.settings;
  const { error, isLoading, value: url } = iconService.icon;

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <div
        className={cn(
          "max-w-full rounded-control border border-solid border-divider",
          backdrop === EPictureBackdrop.CHECKERBOARD && "checkerboard"
        )}
        style={{
          aspectRatio: `${columns} / ${rows}`,
          backgroundColor: backdrop === EPictureBackdrop.CHECKERBOARD ? undefined : PICTURE_BACKDROP_COLORS[backdrop],
          width: columns * Math.min(INVENTORY_ICON_GRID_SQUARE_BASE, MOST_HEIGHT / rows),
        }}
      >
        {url ? (
          <img
            className={cn("block size-full object-contain", isLoading ? "opacity-60" : null)}
            src={url}
            alt={"The model's icon"}
          />
        ) : null}
      </div>

      <Typography
        className={cn("mt-1 block wrap-anywhere", error ? "text-error" : "text-text-secondary")}
        variant={"caption"}
      >
        {error ? error.message : `${columns * density} × ${rows * density} pixels`}
      </Typography>
    </div>
  );
}
