import { BaseComponentProps } from "@xrf/ui/element-types";
import { ArrowOutwardIcon } from "@xrf/ui/icons/arrow-outward";
import { Card, CardActionArea } from "@xrf/ui/layout/card";
import { StatusPill } from "@xrf/ui/status-pill";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { CSSProperties, ReactElement } from "react";

import { HomeGroupLabel } from "@/core/home/components/HomeGroupLabel";
import { toAccentColor, useHomeActions } from "@/core/home/lib";
import { EToolStatus, IToolDescriptor, IToolGroup, TOOL_TAG_LABELS } from "@/core/routing/tool";

interface IHomeCardProps extends BaseComponentProps {
  tool: IToolDescriptor;
  group: IToolGroup;
  /** Whether the card names its group, for a grid without a heading above it. */
  isGroupNamed?: boolean;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * Card of one tool in the home catalog's grid.
 */
export function HomeCard({
  "data-testid": dataTestId = "home-card",
  id,
  className,
  tool,
  group,
  isGroupNamed,
  onOpen,
}: IHomeCardProps): ReactElement {
  const { onWarm, onClick } = useHomeActions(tool, onOpen);

  const isPlanned: boolean = tool.status === EToolStatus.PLANNED;

  return (
    <Card data-testid={dataTestId} id={id} className={cn("h-full", className)}>
      <CardActionArea
        aria-label={tool.label}
        className={cn(
          "group block h-full",
          "focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-primary"
        )}
        onFocus={onWarm}
        onMouseEnter={onWarm}
        onClick={onClick}
      >
        <div className={"flex h-full flex-col gap-3 p-4"}>
          <div className={"flex items-start justify-between gap-2"}>
            <span
              aria-hidden={true}
              className={cn(
                "grid size-12 shrink-0 place-items-center rounded-[12px] text-(--home-accent) [&>svg]:text-[1.75rem]",
                // The edge carries the group's colour, so the fill can stay faint behind the label.
                "bg-(--home-accent)/5 inset-ring inset-ring-(--home-accent)/28",
                "transition-[background-color,box-shadow] duration-150",
                "group-hover:bg-(--home-accent)/9 group-hover:inset-ring-(--home-accent)/50",
                "group-focus-visible:bg-(--home-accent)/9 group-focus-visible:inset-ring-(--home-accent)/50",
                isPlanned && "opacity-60"
              )}
              style={{ "--home-accent": toAccentColor(group.accent) } as CSSProperties}
            >
              {tool.icon}
            </span>

            <div className={"flex items-center gap-1.5"}>
              {tool.tag ? <StatusPill label={TOOL_TAG_LABELS[tool.tag]} /> : null}

              {isPlanned ? (
                <StatusPill label={"Planned"} />
              ) : (
                <ArrowOutwardIcon
                  aria-hidden={true}
                  className={cn(
                    "text-editor-action-icon text-primary opacity-0 transition-opacity duration-150",
                    "group-hover:opacity-100 group-focus-visible:opacity-100"
                  )}
                />
              )}
            </div>
          </div>

          <div className={"flex min-w-0 flex-col gap-1"}>
            <Typography
              className={cn("line-clamp-2 leading-[1.3] font-semibold text-text-primary", isPlanned && "opacity-60")}
              component={"h3"}
              variant={"subtitle1"}
            >
              {tool.label}
            </Typography>

            <Typography className={"line-clamp-2 min-h-[2lh] leading-[1.45] text-text-secondary"} variant={"body2"}>
              {tool.description}
            </Typography>
          </div>

          {isGroupNamed ? <HomeGroupLabel className={"mt-auto"} group={group} /> : null}
        </div>
      </CardActionArea>
    </Card>
  );
}
