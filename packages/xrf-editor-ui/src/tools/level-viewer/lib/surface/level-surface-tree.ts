import { ITreeNode } from "@xrf/ui/tree";

import { ILevelSurfaceSummary } from "@/core/level/lib/surface/level-surface-summary";

/**
 * Row of the surfaces tree: a shader, or a shader table entry that uses it.
 */
export type TLevelSurfaceTreeRow =
  { kind: "shader"; shader: string; count: number } | { kind: "entry"; summary: ILevelSurfaceSummary };

/**
 * Shader order that compares numbers by value: `lod_2` before `lod_10`.
 */
const NAME_ORDER: Intl.Collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/**
 * Returns the row id of a shader table entry.
 */
export function toLevelSurfaceEntryId(shaderId: number): string {
  return `entry:${shaderId}`;
}

/**
 * Returns the row id of a shader, which groups its entries.
 */
export function toLevelSurfaceShaderId(shader: string): string {
  return `shader:${shader}`;
}

/**
 * Builds the tree of a level's shader table, `shader -> entry`.
 *
 * A level has one entry per shader and texture set, so entries of one shader differ only in their textures.
 *
 * @param summaries - Entries that name a shader.
 * @param filter - Text to find in a shader or texture, ignoring case, or an exact entry id; empty keeps everything.
 * @returns Shaders by name, with their entries by id.
 */
export function toLevelSurfaceTree(
  summaries: ReadonlyArray<ILevelSurfaceSummary>,
  filter: string
): Array<ITreeNode<TLevelSurfaceTreeRow>> {
  const needle: string = filter.trim().toLowerCase();
  const shaders: Map<string, Array<ILevelSurfaceSummary>> = new Map();

  for (const summary of summaries) {
    if (needle && !isMatched(summary, needle)) {
      continue;
    }

    const group: Array<ILevelSurfaceSummary> = shaders.get(summary.shader) ?? [];

    group.push(summary);
    shaders.set(summary.shader, group);
  }

  return Array.from(shaders.entries())
    .sort(([first], [second]) => NAME_ORDER.compare(first, second))
    .map(([shader, entries]: [string, Array<ILevelSurfaceSummary>]) => ({
      children: entries.map((summary: ILevelSurfaceSummary) => ({
        id: toLevelSurfaceEntryId(summary.shaderId),
        label: `${summary.shaderId} · ${summary.textures[0] ?? "no texture"}`,
        payload: { kind: "entry" as const, summary },
      })),
      id: toLevelSurfaceShaderId(shader),
      label: shader,
      payload: { count: entries.length, kind: "shader" as const, shader },
    }));
}

/**
 * Lists the ids of all shader rows, which are opened to show the matches of a filter.
 */
export function listLevelSurfaceGroupIds(nodes: ReadonlyArray<ITreeNode<TLevelSurfaceTreeRow>>): Array<string> {
  return nodes.map((node: ITreeNode<TLevelSurfaceTreeRow>) => node.id);
}

/**
 * Returns whether an entry's shader or a texture contains the text, or its id equals it.
 */
function isMatched(summary: ILevelSurfaceSummary, needle: string): boolean {
  return (
    summary.shader.toLowerCase().includes(needle) ||
    summary.textures.some((texture: string) => texture.toLowerCase().includes(needle)) ||
    String(summary.shaderId) === needle
  );
}
