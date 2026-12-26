import { formatBytes } from "@xrf/format";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { ARCHIVE_OVERRIDE_ROW_HEIGHT, EArchiveOverrideRow, IArchiveOverridePathRow } from "./archive-override-rows";

export interface IArchiveOverridePathRowProps extends BaseComponentProps {
  row: IArchiveOverridePathRow;
  /** Opens the file this row names. */
  onOpen: (name: string) => void;
}

/**
 * Row of one overridden engine path, above its copies.
 */
export function ArchiveOverridePathRow({
  "data-testid": dataTestId = "archive-override-row",
  id,
  className,
  row,
  onOpen,
}: IArchiveOverridePathRowProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      data-kind={EArchiveOverrideRow.PATH}
      id={id}
      className={cn("flex cursor-pointer items-center gap-2 rounded-surface px-2 hover:bg-action-hover", className)}
      style={{ height: ARCHIVE_OVERRIDE_ROW_HEIGHT }}
      role={"button"}
      tabIndex={-1}
      title={"Open this file"}
      onClick={() => onOpen(row.entry.name)}
    >
      <Typography className={"monospace min-w-0 grow overflow-hidden text-ellipsis"} variant={"body2"} noWrap={true}>
        {row.entry.name}
      </Typography>

      <Typography className={"shrink-0 text-text-secondary"} variant={"caption"}>
        {`${row.copies} copies`}
      </Typography>

      <Typography className={"min-w-18 shrink-0 text-right text-text-secondary"} variant={"caption"}>
        {`${formatBytes(row.hiddenSize)} hidden`}
      </Typography>
    </div>
  );
}
