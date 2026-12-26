import { renderCodeSpans } from "@xrf/ui/code/spans";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, ReactNode } from "react";

import { IToolHelp } from "@/core/routing/tool";

import { ToolHelpRelated } from "./ToolHelpRelated";
import { ToolHelpSection } from "./ToolHelpSection";
import { ToolHelpShortcuts } from "./ToolHelpShortcuts";

export interface IToolHelpContentProps extends BaseComponentProps {
  help: IToolHelp;
  /** Called after navigating to a related tool, so the host can close. */
  onNavigated?: () => void;
}

/**
 * Body of a tool's help, the same wherever it is shown.
 */
export function ToolHelpContent({
  "data-testid": dataTestId = "tool-help-content",
  id,
  className,
  help,
  onNavigated,
}: IToolHelpContentProps): ReactElement {
  const sections: Array<ReactNode> = [];

  if (help.workflow?.length) {
    sections.push(<ToolHelpSection key={"workflow"} title={"Typical workflow"} items={help.workflow} isOrdered />);
  }

  if (help.nuances?.length) {
    sections.push(<ToolHelpSection key={"nuances"} title={"Nuances"} items={help.nuances} />);
  }

  if (help.limitations?.length) {
    sections.push(<ToolHelpSection key={"limitations"} title={"Limitations"} items={help.limitations} />);
  }

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col gap-4", className)}>
      <Typography className={"leading-panel"} variant={"body2"}>
        {renderCodeSpans(help.summary)}
      </Typography>

      {sections}

      <ToolHelpShortcuts />

      {help.relatedTools?.length ? (
        <ToolHelpRelated relatedTools={help.relatedTools} onNavigated={onNavigated} />
      ) : null}
    </div>
  );
}
