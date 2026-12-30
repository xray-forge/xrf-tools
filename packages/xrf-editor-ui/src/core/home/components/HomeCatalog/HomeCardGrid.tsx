import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { HomeCard } from "@/core/home/components/HomeCard";
import { ICatalogEntry, ICatalogSection, isXrayStart } from "@/core/home/lib";
import { IToolDescriptor } from "@/core/routing/tool";

import { HomeGroupHeading } from "./HomeGroupHeading";
import { HomeXrayHeading } from "./HomeXrayHeading";

interface IHomeCardGridProps extends BaseComponentProps {
  sections: ReadonlyArray<ICatalogSection>;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * Grid view of the catalog: a grid of cards per section, under the section's heading.
 */
export function HomeCardGrid({
  "data-testid": dataTestId = "home-card-grid",
  id,
  className,
  sections,
  onOpen,
}: IHomeCardGridProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col gap-10", className)}>
      {sections.map((section: ICatalogSection, sectionIndex: number) => (
        <div key={`${section.platform}-${section.group?.id}`} className={"flex flex-col gap-3"}>
          {isXrayStart(sections, sectionIndex) ? (
            <HomeXrayHeading className={cn("pb-2", sectionIndex > 0 && "border-t border-divider pt-5")} />
          ) : null}

          {section.group ? <HomeGroupHeading group={section.group} /> : null}

          <div className={"grid grid-cols-[repeat(auto-fill,minmax(16rem,1fr))] gap-4"}>
            {section.entries.map(({ tool, group }: ICatalogEntry) => (
              <HomeCard key={tool.id} tool={tool} group={group} isGroupNamed={section.group === null} onOpen={onOpen} />
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}
