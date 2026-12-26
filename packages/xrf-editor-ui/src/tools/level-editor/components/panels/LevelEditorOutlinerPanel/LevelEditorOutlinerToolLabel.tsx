import { formatCount } from "@xrf/format";
import { Nullable } from "@xrf/types";
import { WarningAmberIcon } from "@xrf/ui/icons/warning-amber";
import { Tooltip } from "@xrf/ui/overlay";
import { TreeRowLabel } from "@xrf/ui/tree";
import { ReactElement } from "react";

interface ILevelEditorOutlinerToolLabelProps {
  label: string;
  /** Object or element counts shown beside the label, or null before they are read. */
  caption: Nullable<string>;
  /** Number of scene problems on the tool. */
  findings: number;
}

/**
 * Label of a tool's Outliner row: its name, counts, and a mark when it has problems.
 */
export function LevelEditorOutlinerToolLabel({
  label,
  caption,
  findings,
}: ILevelEditorOutlinerToolLabelProps): ReactElement {
  const warning: string =
    findings === 1 ? "1 problem, listed in Problems" : `${formatCount(findings)} problems, listed in Problems`;

  return (
    <span className={"flex min-w-0 items-center gap-1"}>
      <TreeRowLabel label={label} caption={caption} captionTitle={caption ?? undefined} />

      {findings ? (
        <Tooltip title={warning}>
          <WarningAmberIcon aria-label={warning} className={"shrink-0 text-warning"} fontSize={"inherit"} />
        </Tooltip>
      ) : null}
    </span>
  );
}
