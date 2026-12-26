import { ArchiveUnreadSource } from "@xrf/ipc/types/xrf-editor-archives";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

export interface IArchiveResolutionUnreadRowProps extends BaseComponentProps {
  source: ArchiveUnreadSource;
}

/**
 * Row of a declared source that could not be opened, with the reason.
 */
export function ArchiveResolutionUnreadRow({
  "data-testid": dataTestId = "archive-resolution-unread-row",
  id,
  className,
  source,
}: IArchiveResolutionUnreadRowProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("border-t border-divider py-2", className)}>
      <Typography className={"monospace wrap-anywhere"} variant={"body2"}>
        {source.origin}
      </Typography>

      <Typography className={"monospace wrap-anywhere text-text-secondary"} variant={"body2"}>
        {source.path}
      </Typography>

      <Typography className={"block wrap-anywhere text-warning"} variant={"caption"}>
        {source.reason}
      </Typography>
    </div>
  );
}
