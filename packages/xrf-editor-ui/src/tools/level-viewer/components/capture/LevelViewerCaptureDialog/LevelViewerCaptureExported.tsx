import { useInjection } from "@wirestate/react";
import { getPathName } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback } from "react";

import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";

/**
 * Path of the last export, with a button to show it in its folder; nothing before the first export.
 */
export function LevelViewerCaptureExported({
  "data-testid": dataTestId = "level-viewer-capture-exported",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const resultService: LevelViewerCaptureResultService = useInjection(LevelViewerCaptureResultService);
  const exported: Nullable<string> = resultService.exported.value;

  const onReveal = useCallback(() => void resultService.revealExport(), [resultService]);

  if (!exported) {
    return <></>;
  }

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex items-center gap-2", className)}>
      <Typography className={"monospace truncate"} variant={"caption"} title={exported}>
        {`Exported ${getPathName(exported)}`}
      </Typography>
      <Button size={"small"} onClick={onReveal}>
        Show in folder
      </Button>
    </div>
  );
}
