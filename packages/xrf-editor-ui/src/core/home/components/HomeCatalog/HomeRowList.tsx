import { BaseComponentProps } from "@xrf/ui/element-types";
import { List, ListSubheader } from "@xrf/ui/list";
import { cn } from "@xrf/ui/theme";
import { Fragment, ReactElement } from "react";

import { HomeRow } from "@/core/home/components/HomeRow";
import { ICatalogEntry, ICatalogSection, isXrayStart } from "@/core/home/lib";
import { IToolDescriptor } from "@/core/routing/tool";

import { HomeGroupHeading } from "./HomeGroupHeading";
import { HomeXrayHeading } from "./HomeXrayHeading";

interface IHomeRowListProps extends BaseComponentProps {
  sections: ReadonlyArray<ICatalogSection>;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * List view of the catalog: every section in one dense list, separated by the section headings.
 */
export function HomeRowList({
  "data-testid": dataTestId = "home-row-list",
  id,
  className,
  sections,
  onOpen,
}: IHomeRowListProps): ReactElement {
  return (
    <List data-testid={dataTestId} id={id} className={className} aria-label={"Tools"} disablePadding={true}>
      {sections.map((section: ICatalogSection, sectionIndex: number) => (
        <Fragment key={`${section.platform}-${section.group?.id}`}>
          {isXrayStart(sections, sectionIndex) ? (
            <ListSubheader
              disableGutters={true}
              disableSticky={true}
              className={cn(
                "bg-transparent px-2 pb-3 leading-[unset]",
                sectionIndex > 0 && "mt-6 border-t border-divider pt-5"
              )}
            >
              <HomeXrayHeading />
            </ListSubheader>
          ) : null}

          {section.group ? (
            <ListSubheader
              disableGutters={true}
              disableSticky={true}
              className={cn(
                "bg-transparent px-2 pb-1 leading-[unset]",
                sectionIndex === 0 || isXrayStart(sections, sectionIndex) ? "pt-0" : "pt-4"
              )}
            >
              <HomeGroupHeading group={section.group} />
            </ListSubheader>
          ) : null}

          {section.entries.map(({ tool, group }: ICatalogEntry) => (
            <HomeRow
              key={tool.id}
              tool={tool}
              group={group}
              // A row names its group only when no heading above it does.
              isGroupNamed={section.group === null}
              onOpen={onOpen}
            />
          ))}
        </Fragment>
      ))}
    </List>
  );
}
