import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";
import { NavigateFunction, useNavigate } from "react-router-dom";

import { selectRelatedTools } from "@/core/help/lib/related";
import { EToolId, IToolDescriptor } from "@/core/routing/tool";

export interface IToolHelpRelatedProps extends BaseComponentProps {
  relatedTools: ReadonlyArray<EToolId>;
  /** Called after navigating to a related tool, so the host can close. */
  onNavigated?: () => void;
}

/**
 * Chips that open the other tools of the same workflow.
 */
export function ToolHelpRelated({
  "data-testid": dataTestId = "tool-help-related",
  id,
  className,
  relatedTools,
  onNavigated,
}: IToolHelpRelatedProps): Nullable<ReactElement> {
  const navigate: NavigateFunction = useNavigate();
  const tools: Array<IToolDescriptor> = selectRelatedTools(relatedTools);

  return tools.length ? (
    <div data-testid={dataTestId} id={id} className={className}>
      <Typography className={"mb-1.5 text-text-primary"} variant={"subtitle2"}>
        Related tools
      </Typography>

      <div className={"flex flex-wrap gap-2"}>
        {tools.map((tool: IToolDescriptor) => (
          <Chip
            key={tool.id}
            className={"px-2 py-4"}
            icon={tool.icon}
            label={tool.label}
            color={"primary"}
            size={"small"}
            variant={"outlined"}
            onClick={() => {
              navigate(tool.path);
              onNavigated?.();
            }}
          />
        ))}
      </div>
    </div>
  ) : null;
}
