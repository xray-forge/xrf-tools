import { formatBytes } from "@xrf/format";
import { Chip, chipClasses } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { BADGE_FONT_SIZE, cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeAssetContainer, isLooseContainer } from "@/core/assets/lib/container";

import { ARCHIVE_OVERRIDE_ROW_HEIGHT, EArchiveOverrideRow, IArchiveOverrideCopyRow } from "./archive-override-rows";

export interface IArchiveOverrideCopyRowProps extends BaseComponentProps {
  row: IArchiveOverrideCopyRow;
}

/**
 * Row of one copy of an overridden path, with its rank in the search order.
 */
export function ArchiveOverrideCopyRow({
  "data-testid": dataTestId = "archive-override-row",
  id,
  className,
  row,
}: IArchiveOverrideCopyRowProps): ReactElement {
  const container: string = describeAssetContainer(row.container);

  return (
    <div
      data-testid={dataTestId}
      data-kind={EArchiveOverrideRow.COPY}
      id={id}
      className={cn("flex items-center gap-2 pr-2 pl-6", row.isWinner ? "opacity-100" : "opacity-70", className)}
      style={{ height: ARCHIVE_OVERRIDE_ROW_HEIGHT }}
    >
      <Typography className={"w-4 shrink-0 text-text-secondary"} variant={"caption"}>
        {row.rank}
      </Typography>

      <Typography
        className={"monospace min-w-0 grow overflow-hidden text-ellipsis"}
        variant={"caption"}
        noWrap={true}
        title={container}
      >
        {container}
      </Typography>

      <Chip
        className={"h-4.5 shrink-0"}
        sx={{ [`& .${chipClasses.label}`]: { paddingX: 0.75, fontSize: BADGE_FONT_SIZE } }}
        size={"small"}
        variant={"outlined"}
        label={isLooseContainer(row.container) ? "Loose" : "Archived"}
      />

      {row.isWinner ? (
        <Chip
          className={"h-4.5 shrink-0"}
          sx={{ [`& .${chipClasses.label}`]: { paddingX: 0.75, fontSize: BADGE_FONT_SIZE } }}
          size={"small"}
          color={"primary"}
          label={"Loaded"}
          title={"The copy the engine loads"}
        />
      ) : null}

      <Typography className={"min-w-18 shrink-0 text-right text-text-secondary"} variant={"caption"}>
        {formatBytes(row.sizeReal)}
      </Typography>
    </div>
  );
}
