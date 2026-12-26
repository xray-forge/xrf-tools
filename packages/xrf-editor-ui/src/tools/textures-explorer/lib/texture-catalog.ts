import {
  ETextureRole,
  TextureBadges,
  TextureCatalog,
  TextureEntry,
  TextureMaterialSummary,
  TextureRole,
  TextureSource,
} from "@xrf/ipc/types/xrf-editor-textures";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable, Optional } from "@xrf/types";

import { isLooseContainer } from "@/core/assets/lib/container";

/**
 * Condition of a texture, from its listing and its descriptor.
 */
export enum ETextureBadge {
  /** Both halves of the declared bump pair resolved to the files the descriptor names. */
  BUMPED = "bumped",
  /** The bump shader runs, but at least one half is missing or replaced by the engine's dummy. */
  DEGRADED = "degraded",
  /** The descriptor names a detail texture and sets one of the two flags that enable it. */
  DETAIL = "detail",
  /** The engine skips the whole descriptor, with its bump declaration, because of its texture type. */
  ENGINE_SKIPPED = "engineSkipped",
  /** The texture has a `.thm` that cannot be parsed. */
  UNREADABLE = "unreadable",
  /** A descriptor without a texture beside it, which the engine still reads. */
  ORPHAN = "orphan",
  /** A file named as a bump half that no descriptor declares, so the engine never binds it. */
  UNREFERENCED = "unreferenced",
  /** The file the roots resolve to is inside an archive volume, so it can be read but not written. */
  ARCHIVED = "archived",
}

/**
 * Texture of the browsed roots, with its files and the summary of its descriptor.
 */
export interface ITextureNode {
  /** Engine reference, or the path of a loose file below its root. */
  reference: string;
  /** Source the texture is opened by. */
  source: TextureSource;
  role: TextureRole;
  texture: Nullable<XrayAsset>;
  descriptor: Nullable<XrayAsset>;
  /** Listed halves of the bump pair its descriptor declares, which get no rows of their own. */
  halves: ReadonlyArray<TextureEntry>;
  /** Summary of its descriptor, or null when it has none or it is not read yet. */
  summary: Nullable<TextureMaterialSummary>;
  badges: ReadonlySet<ETextureBadge>;
}

/**
 * Label, explanation and severity colour of a badge.
 */
export interface ITextureBadgeDescriptor {
  label: string;
  /** Meaning of the badge, shown as a tooltip. */
  description: string;
  color: "default" | "success" | "info" | "warning" | "error";
}

const BADGE_DESCRIPTORS: Record<ETextureBadge, ITextureBadgeDescriptor> = {
  [ETextureBadge.BUMPED]: {
    color: "success",
    description: "Both halves of the declared bump pair are the files the descriptor names.",
    label: "Bumped",
  },
  [ETextureBadge.DEGRADED]: {
    color: "warning",
    description:
      "The engine takes the bump shader path but binds its flat dummy or nothing at all for a half, so the surface " +
      "renders flat while paying for the bump.",
    label: "Degraded",
  },
  [ETextureBadge.DETAIL]: {
    color: "info",
    description: "The descriptor names a detail texture and sets a flag that switches it on.",
    label: "Detail",
  },
  [ETextureBadge.ENGINE_SKIPPED]: {
    color: "warning",
    description:
      "The descriptor's texture type is one the engine skips whole, so its bump declaration is never read however " +
      "complete it looks.",
    label: "Skipped type",
  },
  [ETextureBadge.UNREADABLE]: {
    color: "error",
    description: "A descriptor file sits beside the texture and does not parse as one.",
    label: "Unreadable",
  },
  [ETextureBadge.ORPHAN]: {
    color: "info",
    description: "A descriptor with no texture beside it. The engine reads it either way.",
    label: "No texture",
  },
  [ETextureBadge.UNREFERENCED]: {
    color: "default",
    description: "A file named as a bump half that no descriptor declares, so the engine never binds it.",
    label: "Unreferenced",
  },
  [ETextureBadge.ARCHIVED]: {
    color: "default",
    description:
      "The file the roots answer with is inside a .db or .xrfdb volume. It reads and shows like any other, and " +
      "nothing can " +
      "write it where it is.",
    label: "Archived",
  },
};

/**
 * Returns the label, explanation and colour of a badge.
 *
 * @param badge - Badge to describe.
 */
export function describeTextureBadge(badge: ETextureBadge): ITextureBadgeDescriptor {
  return BADGE_DESCRIPTORS[badge];
}

/**
 * Joins the listing with the descriptor summaries and folds each declared bump pair into the texture that declares it.
 *
 * @param entries - Listed textures, one entry per engine reference.
 * @param summaries - Summary of each descriptor; empty while they are still being read.
 * @returns One node per texture, in listing order.
 */
export function buildTextureNodes(
  entries: ReadonlyArray<TextureEntry>,
  summaries: ReadonlyArray<TextureMaterialSummary>
): Array<ITextureNode> {
  const byReference: Map<string, TextureEntry> = new Map(
    entries.map((entry: TextureEntry) => [entry.reference, entry])
  );
  const summaryByReference: Map<string, TextureMaterialSummary> = new Map(
    summaries.map((summary: TextureMaterialSummary) => [summary.reference, summary])
  );

  // Maps each half of a declared pair to the texture that declares it. The first declaration wins, so a bump shared by
  // two textures is folded into the earlier one.
  const declaredBy: Map<string, string> = new Map();

  for (const summary of summaries) {
    for (const half of [summary.bump?.bump, summary.bump?.companion]) {
      // A descriptor that names its own texture as its bump would remove that texture from the tree.
      if (half && half !== summary.reference && !declaredBy.has(half)) {
        declaredBy.set(half, summary.reference);
      }
    }
  }

  const nodes: Array<ITextureNode> = [];

  for (const entry of entries) {
    if (declaredBy.has(entry.reference)) {
      continue;
    }

    const summary: Nullable<TextureMaterialSummary> = summaryByReference.get(entry.reference) ?? null;

    nodes.push({
      badges: collectBadges(entry, summary, declaredBy),
      descriptor: entry.descriptor,
      halves: collectHalves(summary, byReference),
      reference: entry.reference,
      role: entry.role,
      source: entry.source,
      summary,
      texture: entry.texture,
    });
  }

  return nodes;
}

/**
 * Returns the path that places a node in the tree.
 *
 * @param node - Node to place.
 * @returns Logical path of its texture, or else of its descriptor, or its reference when it has neither.
 */
export function toTextureNodePath(node: ITextureNode): string {
  return node.texture?.logicalPath ?? node.descriptor?.logicalPath ?? node.reference;
}

/**
 * Filters nodes by badge. A node passes when it has any of the selected badges.
 *
 * @param nodes - Every node of the browsed roots.
 * @param badges - Selected badges; empty for no filter.
 * @returns The matching nodes.
 */
export function filterTextureNodes(
  nodes: ReadonlyArray<ITextureNode>,
  badges: ReadonlySet<ETextureBadge>
): Array<ITextureNode> {
  if (!badges.size) {
    return [...nodes];
  }

  return nodes.filter((node: ITextureNode) => [...badges].some((badge: ETextureBadge) => node.badges.has(badge)));
}

/**
 * Counts the nodes with each badge.
 *
 * @param nodes - Every node of the browsed roots, unfiltered.
 * @returns Number of nodes per badge, with zero for an unused one.
 */
export function countTextureBadges(nodes: ReadonlyArray<ITextureNode>): Map<ETextureBadge, number> {
  const counts: Map<ETextureBadge, number> = new Map(
    Object.values(ETextureBadge).map((badge: ETextureBadge) => [badge, 0])
  );

  for (const node of nodes) {
    for (const badge of node.badges) {
      counts.set(badge, (counts.get(badge) ?? 0) + 1);
    }
  }

  return counts;
}

/**
 * Returns the path of a `textures.ltx` in the roots, whose declarations the explorer does not read.
 *
 * @param catalog - Listing of the roots, or null when nothing is open.
 * @returns Logical path of the file, or null when the roots hold none.
 */
export function selectUnreadTexturesLtx(catalog: Nullable<TextureCatalog>): Nullable<string> {
  return catalog?.texturesLtx?.logicalPath ?? null;
}

/**
 * Returns the declared halves of a bump pair that the listing holds.
 */
function collectHalves(
  summary: Nullable<TextureMaterialSummary>,
  byReference: ReadonlyMap<string, TextureEntry>
): Array<TextureEntry> {
  if (!summary?.bump) {
    return [];
  }

  return [summary.bump.bump, summary.bump.companion]
    .map((half: string) => byReference.get(half))
    .filter((entry: Optional<TextureEntry>): entry is TextureEntry => Boolean(entry));
}

/**
 * Badge of each flag in a descriptor summary.
 *
 * It is keyed by the backend's type, so a flag added there does not compile until it has a badge.
 */
const SWEEP_BADGES: Record<keyof TextureBadges, ETextureBadge> = {
  isBumped: ETextureBadge.BUMPED,
  isDegraded: ETextureBadge.DEGRADED,
  isDetailAssociated: ETextureBadge.DETAIL,
  isEngineSkipped: ETextureBadge.ENGINE_SKIPPED,
  isUnreadable: ETextureBadge.UNREADABLE,
};

/**
 * Returns the badges of a node, from its descriptor summary and its listing entry.
 */
function collectBadges(
  entry: TextureEntry,
  summary: Nullable<TextureMaterialSummary>,
  declaredBy: ReadonlyMap<string, string>
): ReadonlySet<ETextureBadge> {
  const badges: Set<ETextureBadge> = new Set();

  for (const [verdict, badge] of Object.entries(SWEEP_BADGES) as Array<[keyof TextureBadges, ETextureBadge]>) {
    if (summary?.badges[verdict]) {
      badges.add(badge);
    }
  }

  if (!entry.texture && entry.descriptor) {
    badges.add(ETextureBadge.ORPHAN);
  }

  if (entry.role !== ETextureRole.TEXTURE && !declaredBy.has(entry.reference)) {
    badges.add(ETextureBadge.UNREFERENCED);
  }

  if (entry.texture && !isLooseContainer(entry.texture.container)) {
    badges.add(ETextureBadge.ARCHIVED);
  }

  return badges;
}
