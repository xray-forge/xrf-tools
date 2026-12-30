import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { ICatalogTagFilter } from "@/core/home/lib";
import { EToolTag, TOOL_TAG_LABELS } from "@/core/routing/tool";

interface IHomeTagFiltersProps extends BaseComponentProps {
  filters: ReadonlyArray<ICatalogTagFilter>;
  /** Selected tag, or null for tools with any tag or none. */
  selectedTag: Nullable<EToolTag>;
  onSelectTag: (tag: Nullable<EToolTag>) => void;
}

/**
 * Chips that narrow the catalog to the tools with a tag, in every group.
 */
export function HomeTagFilters({
  "data-testid": dataTestId = "home-tag-filters",
  id,
  className,
  filters,
  selectedTag,
  onSelectTag,
}: IHomeTagFiltersProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex shrink-0 gap-1.5", className)}>
      {filters.map(({ tag, count }: ICatalogTagFilter) => {
        const isSelected: boolean = selectedTag === tag;

        return (
          <Chip
            aria-pressed={isSelected}
            key={tag}
            size={"small"}
            label={`${TOOL_TAG_LABELS[tag]} ${count}`}
            color={isSelected ? "primary" : "default"}
            variant={isSelected ? "filled" : "outlined"}
            onClick={() => onSelectTag(isSelected ? null : tag)}
          />
        );
      })}
    </div>
  );
}
