import { getPathName } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";
import { ReactElement } from "react";

import { Chip } from "#/badge";
import { EditorPanelEmpty } from "#/editor/panel";
import { BaseComponentProps } from "#/element-types";
import { List, ListItem, ListItemButton } from "#/list";
import { Typography } from "#/typography";

/**
 * Place a finding opens.
 */
export interface IEditorFindingLocation {
  /** Engine path of the file to open. */
  path: string;
  /** Line from one, or null when the finding names only the file. */
  line: Nullable<number>;
}

/**
 * Problem found while reading a tool's project.
 */
export interface IEditorFinding {
  rule: string;
  subject: Nullable<string>;
  message: string;
  /** Place the finding opens; absent when it has none. */
  location?: IEditorFindingLocation;
}

export interface IEditorFindingsListProps extends BaseComponentProps {
  findings: ReadonlyArray<IEditorFinding>;
  /** Prefix removed from rule labels, including its separator. */
  rulePrefix?: string;
  /** Description of what was checked, shown when there are no problems. */
  emptyDescription: string;
  /** Notice that the findings are incomplete, shown above them and instead of the empty result. */
  status?: Nullable<string>;
  /** Called when a finding with a location is chosen. */
  onSelect?: (location: IEditorFindingLocation) => void;
}

/**
 * List of project findings, or a statement that there are none.
 *
 * Rules and subjects are shortened, with the full identifiers in tooltips.
 */
export function EditorFindingsList({
  "data-testid": dataTestId = "editor-problems-list",
  id,
  className,
  findings,
  rulePrefix = "",
  emptyDescription,
  status = null,
  onSelect,
}: IEditorFindingsListProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={className}>
      {status ? <EditorPanelEmpty data-testid={"editor-problems-status"} label={status} /> : null}

      {findings.length ? (
        <List dense disablePadding>
          {findings.map((finding: IEditorFinding, index: number) => {
            const rule: string = finding.rule.startsWith(rulePrefix)
              ? finding.rule.slice(rulePrefix.length)
              : finding.rule;
            const subject: Nullable<string> = finding.subject ? getPathName(finding.subject) || finding.subject : null;

            const location: Optional<IEditorFindingLocation> = onSelect ? finding.location : undefined;
            const content: ReactElement = (
              <>
                <div className={"flex min-w-0 flex-wrap items-center gap-1.5"}>
                  <Chip
                    className={"max-w-full"}
                    size={"small"}
                    variant={"outlined"}
                    label={rule}
                    title={finding.rule}
                  />

                  {subject ? (
                    <Typography
                      className={"monospace min-w-0 wrap-anywhere text-text-secondary"}
                      component={"span"}
                      variant={"caption"}
                      title={finding.subject ?? undefined}
                    >
                      {subject}
                    </Typography>
                  ) : null}
                </div>

                <Typography className={"mt-1 wrap-anywhere text-text-secondary"} variant={"body2"}>
                  {finding.message}
                </Typography>
              </>
            );

            return (
              <ListItem
                key={`${finding.rule}-${finding.subject}-${index}`}
                data-testid={"editor-problems-row"}
                className={"block"}
                divider
                disablePadding={Boolean(location)}
              >
                {location ? (
                  <ListItemButton className={"block"} onClick={() => onSelect?.(location)}>
                    {content}
                  </ListItemButton>
                ) : (
                  content
                )}
              </ListItem>
            );
          })}
        </List>
      ) : status ? null : (
        <EditorPanelEmpty label={`No problems found. ${emptyDescription}`} />
      )}
    </div>
  );
}
