import { formatPercent } from "@xrf/format";
import { ReactElement } from "react";

import { ButtonBase, IconButton } from "#/button";
import { CenterFocusStrongIcon } from "#/icons/center-focus-strong";
import { ZoomInIcon } from "#/icons/zoom-in";
import { ZoomOutIcon } from "#/icons/zoom-out";
import { Paper } from "#/layout/card";
import { Tooltip } from "#/overlay";
import { Typography } from "#/typography";

interface IViewportControlsProps {
  /**
   * Current scale and the action that returns it to one to one; omit it for a scene, where a scale means nothing.
   */
  zoom?: {
    scale: number;
    onActualSize: () => void;
  };
  onZoomIn: () => void;
  onZoomOut: () => void;
  onReset: () => void;
}

/**
 * Zoom and reset buttons in the corner of a picture or scene viewport.
 */
export function ViewportControls({ zoom, onZoomIn, onZoomOut, onReset }: IViewportControlsProps): ReactElement {
  return (
    <Paper
      data-testid={"viewport-controls"}
      className={"absolute right-2 bottom-2 flex items-center gap-1 p-1"}
      variant={"outlined"}
    >
      <Tooltip describeChild title={"Zoom out"}>
        <IconButton aria-label={"Zoom out"} size={"small"} onClick={onZoomOut}>
          <ZoomOutIcon fontSize={"small"} />
        </IconButton>
      </Tooltip>

      {zoom ? (
        <Tooltip describeChild title={"Actual size"}>
          <ButtonBase aria-label={"Actual size"} className={"rounded-surface px-1 py-0.5"} onClick={zoom.onActualSize}>
            <Typography className={"min-w-11 text-center text-text-secondary"} variant={"caption"}>
              {formatPercent(zoom.scale)}
            </Typography>
          </ButtonBase>
        </Tooltip>
      ) : null}

      <Tooltip describeChild title={"Zoom in"}>
        <IconButton aria-label={"Zoom in"} size={"small"} onClick={onZoomIn}>
          <ZoomInIcon fontSize={"small"} />
        </IconButton>
      </Tooltip>

      <Tooltip describeChild title={"Reset view"}>
        <IconButton aria-label={"Reset view"} size={"small"} onClick={onReset}>
          <CenterFocusStrongIcon fontSize={"small"} />
        </IconButton>
      </Tooltip>
    </Paper>
  );
}
