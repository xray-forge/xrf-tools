import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { ICatalogGroupFilter } from "@/core/home/lib";
import { EToolGroupId } from "@/core/routing/tool";

interface IHomeGroupFiltersProps extends BaseComponentProps {
  filters: ReadonlyArray<ICatalogGroupFilter>;
  /** Selected group, or null for all groups. */
  selectedGroupId: Nullable<EToolGroupId>;
  /** Number of tools in all groups, shown on the `All` chip. */
  totalCount: number;
  onSelectGroup: (groupId: Nullable<EToolGroupId>) => void;
}

/**
 * Row of chips that filters the catalog by group.
 */
export function HomeGroupFilters({
  "data-testid": dataTestId = "home-group-filters",
  id,
  className,
  filters,
  selectedGroupId,
  totalCount,
  onSelectGroup,
}: IHomeGroupFiltersProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-wrap gap-1.5", className)}>
      <Chip
        aria-pressed={selectedGroupId === null}
        size={"small"}
        label={`All ${totalCount}`}
        color={selectedGroupId === null ? "primary" : "default"}
        variant={selectedGroupId === null ? "filled" : "outlined"}
        onClick={() => onSelectGroup(null)}
      />

      {filters.map(({ group, count }: ICatalogGroupFilter) => {
        const isSelected: boolean = selectedGroupId === group.id;

        return (
          <Chip
            aria-pressed={isSelected}
            key={group.id}
            size={"small"}
            label={`${group.label} ${count}`}
            color={isSelected ? "primary" : "default"}
            variant={isSelected ? "filled" : "outlined"}
            onClick={() => onSelectGroup(isSelected ? null : group.id)}
          />
        );
      })}
    </div>
  );
}
