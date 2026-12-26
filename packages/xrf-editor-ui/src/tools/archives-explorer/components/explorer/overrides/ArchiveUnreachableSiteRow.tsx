import { Chip, chipClasses } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { BADGE_FONT_SIZE, cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { ARCHIVE_OVERRIDE_ROW_HEIGHT } from "./archive-override-rows";

export interface IArchiveUnreachableSiteRowProps extends BaseComponentProps {
  /** Location of the copy as the backend renders it: a loose path, or a volume and the entry's authored name. */
  site: string;
  /** Rank among the copies of this path, counted from one. */
  rank: number;
  /** Whether this is the copy the source resolves, not the unreachable one. */
  isKept: boolean;
}

/**
 * Row of one copy in a path collision, with its rank.
 */
export function ArchiveUnreachableSiteRow({
  "data-testid": dataTestId = "archive-unreachable-site-row",
  id,
  className,
  site,
  rank,
  isKept,
}: IArchiveUnreachableSiteRowProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("flex items-center gap-2 pr-2 pl-6", isKept ? "opacity-100" : "opacity-70", className)}
      style={{ height: ARCHIVE_OVERRIDE_ROW_HEIGHT }}
    >
      <Typography className={"w-4 shrink-0 text-text-secondary"} variant={"caption"}>
        {rank}
      </Typography>

      <Typography
        className={"monospace min-w-0 grow overflow-hidden text-ellipsis"}
        variant={"caption"}
        noWrap={true}
        title={site}
      >
        {site}
      </Typography>

      <Chip
        className={"h-4.5 shrink-0"}
        sx={{ [`& .${chipClasses.label}`]: { paddingX: 0.75, fontSize: BADGE_FONT_SIZE } }}
        size={"small"}
        color={isKept ? "primary" : "warning"}
        label={isKept ? "Loaded" : "Unreachable"}
        title={isKept ? "The copy the engine loads" : "No lookup reaches this copy"}
      />
    </div>
  );
}
