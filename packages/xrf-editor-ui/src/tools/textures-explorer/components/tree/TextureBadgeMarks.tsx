import { BaseComponentProps } from "@xrf/ui/element-types";
import { Box } from "@xrf/ui/layout/stack";
import { ReactElement } from "react";

import {
  describeTextureBadge,
  ETextureBadge,
  ITextureBadgeDescriptor,
} from "@/tools/textures-explorer/lib/texture-catalog";

/**
 * Badges shown as dots, most severe first. An archived texture gets no dot.
 */
const BADGE_ORDER: ReadonlyArray<ETextureBadge> = [
  ETextureBadge.UNREADABLE,
  ETextureBadge.DEGRADED,
  ETextureBadge.ENGINE_SKIPPED,
  ETextureBadge.UNREFERENCED,
  ETextureBadge.ORPHAN,
  ETextureBadge.BUMPED,
  ETextureBadge.DETAIL,
];

/**
 * Theme colour of a dot, by the badge's chip colour.
 */
const BADGE_PALETTE: Record<ITextureBadgeDescriptor["color"], string> = {
  default: "text.disabled",
  error: "error.main",
  info: "info.main",
  success: "success.main",
  warning: "warning.main",
};

interface ITextureBadgeMarksProps extends BaseComponentProps {
  badges: ReadonlySet<ETextureBadge>;
}

/**
 * Badges of a texture as dots beside its name in the tree.
 *
 * Dots keep a row on one line; the filter chips and the tooltips name the badges.
 */
export function TextureBadgeMarks({ badges }: ITextureBadgeMarksProps): ReactElement | null {
  const shown: Array<ETextureBadge> = BADGE_ORDER.filter((badge: ETextureBadge) => badges.has(badge));

  if (!shown.length) {
    return null;
  }

  return (
    <span className={"inline-flex shrink-0 items-center gap-1"}>
      {shown.map((badge: ETextureBadge) => {
        const descriptor: ITextureBadgeDescriptor = describeTextureBadge(badge);

        return (
          <Box
            key={badge}
            aria-label={descriptor.label}
            className={"inline-block size-1.75 rounded-full"}
            component={"span"}
            title={`${descriptor.label}: ${descriptor.description}`}
            sx={{ backgroundColor: BADGE_PALETTE[descriptor.color] }}
          />
        );
      })}
    </span>
  );
}
