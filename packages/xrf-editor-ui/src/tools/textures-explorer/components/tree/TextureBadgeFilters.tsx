import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Tooltip } from "@xrf/ui/overlay";
import { ReactElement, useCallback } from "react";

import {
  describeTextureBadge,
  ETextureBadge,
  ITextureBadgeDescriptor,
} from "@/tools/textures-explorer/lib/texture-catalog";

interface ITextureBadgeFiltersProps extends BaseComponentProps {
  /** Number of textures with each badge in the whole listing, not in the filtered one. */
  counts: ReadonlyMap<ETextureBadge, number>;
  selected: ReadonlySet<ETextureBadge>;
  onChange: (selected: ReadonlySet<ETextureBadge>) => void;
}

/**
 * Row of badge chips that filter the texture tree.
 */
export function TextureBadgeFilters({ counts, selected, onChange }: ITextureBadgeFiltersProps): ReactElement | null {
  const shown: Array<ETextureBadge> = Object.values(ETextureBadge).filter(
    (badge: ETextureBadge) => (counts.get(badge) ?? 0) > 0 || selected.has(badge)
  );

  const onToggle = useCallback(
    (badge: ETextureBadge) => {
      const next: Set<ETextureBadge> = new Set(selected);

      if (!next.delete(badge)) {
        next.add(badge);
      }

      onChange(next);
    },
    [onChange, selected]
  );

  if (!shown.length) {
    return null;
  }

  return (
    <div className={"flex flex-wrap gap-1 border-b border-divider px-3 py-2"}>
      {shown.map((badge: ETextureBadge) => {
        const descriptor: ITextureBadgeDescriptor = describeTextureBadge(badge);
        const isSelected: boolean = selected.has(badge);

        return (
          <Tooltip key={badge} title={descriptor.description}>
            <Chip
              size={"small"}
              color={isSelected ? descriptor.color : "default"}
              variant={isSelected ? "filled" : "outlined"}
              label={`${descriptor.label} ${counts.get(badge) ?? 0}`}
              aria-pressed={isSelected}
              onClick={() => onToggle(badge)}
            />
          </Tooltip>
        );
      })}
    </div>
  );
}
