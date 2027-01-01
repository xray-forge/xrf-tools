import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Nullable } from "@xrf/types";

/**
 * Row of a level's shader table.
 */
export interface ILevelSurfaceSummary {
  /** Position in the table, which surfaces use as their shader id. */
  shaderId: number;
  /** Shader name, or `UNNAMED_LEVEL_SURFACE`. */
  shader: string;
  /** Texture references of the entry, the base texture first. */
  textures: ReadonlyArray<string>;
  descriptor: XraySurfaceDescriptor;
}

/**
 * Label of an entry without a shader, which only keeps its position in the table.
 */
export const UNNAMED_LEVEL_SURFACE: string = "(no shader)";

/**
 * Converts a level's shader table to rows, in the table's order.
 */
export function listLevelSurfaces(surfaces: ReadonlyArray<XraySurfaceDescriptor>): Array<ILevelSurfaceSummary> {
  return surfaces.map(toLevelSurfaceSummary);
}

/**
 * Converts one shader table entry to a row.
 *
 * @param descriptor - Entry as the backend resolved it.
 * @param shaderId - Position in the table.
 * @returns The row.
 */
export function toLevelSurfaceSummary(descriptor: XraySurfaceDescriptor, shaderId: number): ILevelSurfaceSummary {
  return {
    descriptor,
    shader: descriptor.shader ?? UNNAMED_LEVEL_SURFACE,
    shaderId,
    textures: descriptor.textures,
  };
}

/**
 * Returns the rows that name a shader.
 */
export function listNamedLevelSurfaces(summaries: ReadonlyArray<ILevelSurfaceSummary>): Array<ILevelSurfaceSummary> {
  return summaries.filter((summary: ILevelSurfaceSummary) => summary.descriptor.shader !== null);
}

/**
 * Finds an entry again in a new table, by its shader and textures.
 *
 * @param entry - Entry of the old table.
 * @param table - New table, which may number it differently.
 * @returns Shader id of the first match, or null when the entry is gone.
 */
export function findLevelSurface(
  entry: XraySurfaceDescriptor,
  table: ReadonlyArray<XraySurfaceDescriptor>
): Nullable<number> {
  const shaderId: number = table.findIndex(
    (it: XraySurfaceDescriptor) =>
      it.shader === entry.shader &&
      it.textures.length === entry.textures.length &&
      it.textures.every((texture: string, index: number) => texture === entry.textures[index])
  );

  return shaderId === -1 ? null : shaderId;
}

/**
 * Formats an entry as its shader and base texture.
 */
export function describeLevelSurface(summary: ILevelSurfaceSummary): string {
  const [base] = summary.textures;

  return base ? `${summary.shader} · ${base}` : summary.shader;
}
