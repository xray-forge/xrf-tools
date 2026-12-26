import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { Tooltip } from "#/overlay";
import { Typography } from "#/typography";

/**
 * Caption of a file the engine reads from an archive volume.
 */
export const ARCHIVED_CAPTION: string = "db";

interface ITreeRowLabelProps extends BaseComponentProps {
  /** Name of the row, always shown. */
  label: string;
  /** Short word after the name, or null for none. */
  caption?: Nullable<string>;
  /** Meaning of the caption, shown on hover. */
  captionTitle?: string;
}

/**
 * Name of a tree row with an optional dim caption after it.
 */
export function TreeRowLabel({ label, caption = null, captionTitle }: ITreeRowLabelProps): ReactElement {
  return caption ? (
    <div className={"flex min-w-0 items-center gap-1.5"}>
      <span className={"min-w-0 overflow-hidden text-ellipsis"}>{label}</span>

      <Tooltip title={captionTitle ?? ""}>
        <Typography className={"shrink-0 text-text-secondary opacity-75"} component={"span"} variant={"caption"}>
          {caption}
        </Typography>
      </Tooltip>
    </div>
  ) : (
    (label as ReactNode as ReactElement)
  );
}
