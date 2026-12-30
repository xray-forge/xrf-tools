import { BaseComponentProps } from "@xrf/ui/element-types";
import { ListItem, ListItemButton } from "@xrf/ui/list";
import { StatusPill } from "@xrf/ui/status-pill";
import { cn, TREE } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { toAccentColor, useHomeActions } from "@/core/home/lib";
import { EToolStatus, IToolDescriptor, IToolGroup, TOOL_TAG_LABELS } from "@/core/routing/tool";

import { HomeGroupLabel } from "../HomeGroupLabel";

const ROW_COLUMNS: string = `${TREE.iconWidth}px 304px minmax(0, 1fr)`;
const NAMED_ROW_COLUMNS: string = `${ROW_COLUMNS} 132px`;

interface IHomeRowProps extends BaseComponentProps {
  tool: IToolDescriptor;
  group: IToolGroup;
  /** Whether the row names its group, for a list without a heading above it. */
  isGroupNamed?: boolean;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * Row of one tool in the home catalog's list.
 */
export function HomeRow({
  "data-testid": dataTestId = "home-row",
  id,
  className,
  tool,
  group,
  isGroupNamed,
  onOpen,
}: IHomeRowProps): ReactElement {
  const { onWarm, onClick } = useHomeActions(tool, onOpen);

  return (
    <ListItem data-testid={dataTestId} id={id} className={cn("block", className)} disablePadding={true}>
      <ListItemButton
        aria-label={tool.label}
        className={"grid h-tree-row items-center gap-2 px-2 py-0"}
        style={{ gridTemplateColumns: isGroupNamed ? NAMED_ROW_COLUMNS : ROW_COLUMNS }}
        onFocus={onWarm}
        onMouseEnter={onWarm}
        onClick={onClick}
      >
        <span
          aria-hidden={true}
          className={"flex shrink-0 [&>svg]:text-tree-icon"}
          style={{ color: toAccentColor(group.accent) }}
        >
          {tool.icon}
        </span>

        <div className={"flex min-w-0 items-center gap-1.5"}>
          <Typography
            className={"min-w-0 overflow-hidden font-medium text-ellipsis whitespace-nowrap text-text-primary"}
            variant={"body2"}
          >
            {tool.label}
          </Typography>

          {tool.tag ? <StatusPill label={TOOL_TAG_LABELS[tool.tag]} /> : null}
          {tool.status === EToolStatus.PLANNED ? <StatusPill label={"Planned"} /> : null}
        </div>

        <Typography
          variant={"body2"}
          className={"min-w-0 overflow-hidden text-ellipsis whitespace-nowrap text-text-secondary"}
        >
          {tool.description}
        </Typography>

        {isGroupNamed ? <HomeGroupLabel group={group} /> : null}
      </ListItemButton>
    </ListItem>
  );
}
