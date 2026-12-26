import { EMapExportAnnotations, MapExportFormat, MapExportRequest } from "@xrf/ipc/types/xrf-editor-levels";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { RENDER_MAP_MOST_PIXELS } from "@xrf/ipc/types/xrf-renderer-contract";
import { ETextureEncodingFormat, ETextureEncodingQuality } from "@xrf/ipc/types/xrf-texture";
import { assertExhaustive, Nullable } from "@xrf/types";

import { LEVEL_MAP_ANNOTATIONS_EXTENSION } from "./level-map-annotations";

/**
 * Format of a level map export, the `kind` of the backend's export format.
 */
export type TLevelMapExportKind = MapExportFormat["kind"];

/**
 * Export settings of a level map, as chosen in its dialog.
 */
export interface ILevelMapExportSettings {
  kind: TLevelMapExportKind;
  /** Texture format of a DDS. */
  format: ETextureEncodingFormat;
  /** Pixels of the longer side, at most those of the capture. */
  longSide: number;
  /** Colour behind the map, or null to keep its coverage in alpha. */
  backdrop: Nullable<[number, number, number]>;
  /** Whether a DDS has a full mip chain. */
  isMipmapped: boolean;
  /** Annotations over the map or alone, or null for the map only. */
  annotations: Nullable<EMapExportAnnotations>;
}

/**
 * Choices of an export's longer side in pixels, limited to the capture's.
 */
export const LEVEL_MAP_EXPORT_LONG_SIDES: ReadonlyArray<number> = [512, 1024, 2048, 4096, 8192, RENDER_MAP_MOST_PIXELS];

/**
 * Default export: 2048 pixels like the shipped `map_zaton.dds`, with coverage and mips.
 *
 * It uses BC7, which is sharper than the shipped BC3 at the same size.
 */
export const DEFAULT_LEVEL_MAP_EXPORT: ILevelMapExportSettings = {
  kind: "dds",
  format: ETextureEncodingFormat.BC7,
  longSide: 2048,
  backdrop: null,
  isMipmapped: true,
  annotations: null,
};

/**
 * Default colour behind a map exported without its coverage: black, the engine's clear colour.
 */
export const LEVEL_MAP_BACKDROP: [number, number, number] = [0, 0, 0];

/**
 * Returns whether a format is available for the chosen annotations; only annotations alone can be an SVG.
 *
 * @param kind - Export format.
 * @param annotations - Annotations over the map or alone, or null for the map only.
 */
export function isLevelMapExportKindOffered(
  kind: TLevelMapExportKind,
  annotations: Nullable<EMapExportAnnotations>
): boolean {
  return kind !== "svg" || annotations === EMapExportAnnotations.ALONE;
}

/**
 * Returns changed export settings that the backend can write.
 *
 * An SVG becomes a PNG when its annotations are no longer exported alone.
 *
 * @param current - Current settings.
 * @param patch - Settings to change.
 */
export function toLevelMapExportSettings(
  current: ILevelMapExportSettings,
  patch: Partial<ILevelMapExportSettings>
): ILevelMapExportSettings {
  const next: ILevelMapExportSettings = { ...current, ...patch };

  return isLevelMapExportKindOffered(next.kind, next.annotations) ? next : { ...next, kind: "png" };
}

/**
 * Returns the file extension of an export format.
 */
export function toLevelMapExportExtension(kind: TLevelMapExportKind): string {
  switch (kind) {
    case "dds":
      return EXrayExtension.DDS;
    case "png":
      return EXrayExtension.PNG;
    case "tga":
      return EXrayExtension.TGA;
    case "svg":
      return LEVEL_MAP_ANNOTATIONS_EXTENSION;
    default:
      return assertExhaustive(kind);
  }
}

/**
 * Returns the backend's export format for the export settings.
 */
export function toMapExportFormat(settings: ILevelMapExportSettings): MapExportFormat {
  switch (settings.kind) {
    case "dds":
      return {
        kind: "dds",
        format: settings.format,
        quality: ETextureEncodingQuality.SLOW,
        isMipmapped: settings.isMipmapped,
      };
    case "png":
      return { kind: "png" };
    case "tga":
      return { kind: "tga" };
    case "svg":
      return { kind: "svg" };
    default:
      return assertExhaustive(settings.kind);
  }
}

/**
 * Returns the backend request that exports a captured map.
 *
 * @param settings - Export settings.
 * @param path - PNG file of the capture.
 * @param target - File to write.
 * @param captured - Longer side of the capture in pixels, which limits the export's.
 */
export function toMapExportRequest(
  settings: ILevelMapExportSettings,
  path: string,
  target: string,
  captured: number
): MapExportRequest {
  return {
    path,
    target,
    format: toMapExportFormat(settings),
    longSide: toLevelMapExportLongSide(settings, captured),
    backdrop: settings.backdrop,
    annotations: settings.annotations,
  };
}

/**
 * Returns the longer side of an export in pixels, at most the capture's, since an export is never enlarged.
 *
 * @param settings - Export settings.
 * @param captured - Longer side of the capture in pixels.
 */
export function toLevelMapExportLongSide(settings: ILevelMapExportSettings, captured: number): number {
  return Math.min(settings.longSide, captured);
}

/**
 * Returns the width and height of an export in pixels, as the backend computes them.
 *
 * A DDS is rounded to whole blocks of four pixels.
 *
 * @param width - Width of the capture in pixels.
 * @param height - Height of the capture in pixels.
 * @param longSide - Longer side of the export in pixels.
 * @param kind - Export format.
 */
export function toLevelMapExportSize(
  width: number,
  height: number,
  longSide: number,
  kind: TLevelMapExportKind
): [number, number] {
  const longest: number = Math.max(width, height, 1);
  const scale: number = Math.min(Math.max(longSide, 1), longest) / longest;

  function side(pixels: number): number {
    const scaled: number = Math.max(1, Math.round(pixels * scale));

    return kind === "dds" ? Math.max(1, Math.round(scaled / 4)) * 4 : scaled;
  }

  return [side(width), side(height)];
}
