import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";

/**
 * File type offered by a native file dialog: its label and extensions.
 */
export interface IFileFilter {
  name: string;
  extensions: Array<string>;
}

/**
 * Filter for spawn files, such as `all.spawn`.
 */
export const SPAWN_FILE_FILTERS: Array<IFileFilter> = [{ name: "spawn", extensions: [EXrayExtension.SPAWN] }];

/**
 * Filter for OGF visuals.
 */
export const OGF_FILE_FILTERS: Array<IFileFilter> = [{ name: "Ogf visual", extensions: [EXrayExtension.OGF] }];

/**
 * Filter for viewable models: a compiled OGF or the SDK object it is exported from.
 */
export const VISUAL_SOURCE_FILE_FILTERS: Array<IFileFilter> = [
  { name: "Ogf visual or SDK object", extensions: [EXrayExtension.OGF, EXrayExtension.OBJECT] },
];

/**
 * Filter for the files of a texture: its DDS or its `.thm` descriptor.
 */
export const TEXTURE_FILE_FILTERS: Array<IFileFilter> = [
  { name: "Texture or descriptor", extensions: [EXrayExtension.DDS, EXrayExtension.THM] },
];

/**
 * Filter for DDS textures.
 */
export const DDS_FILE_FILTERS: Array<IFileFilter> = [{ name: "dds", extensions: [EXrayExtension.DDS] }];

/**
 * Filter for LTX configurations.
 */
export const LTX_FILE_FILTERS: Array<IFileFilter> = [{ name: "ltx", extensions: [EXrayExtension.LTX] }];

/**
 * Filter for the main file of an SDK Level Editor scene; no game format uses its extension.
 */
export const LEVEL_SCENE_FILE_FILTERS: Array<IFileFilter> = [{ name: "Level Editor scene", extensions: ["level"] }];

/**
 * Filter for SDK libraries stored as `.xr`, such as `gamemtl.xr`.
 */
export const XR_LIBRARY_FILE_FILTERS: Array<IFileFilter> = [{ name: "xr library", extensions: [EXrayExtension.XR] }];

/**
 * Creates one save dialog filter per format, so the chosen extension selects the writer.
 *
 * @param formats - Formats in the order the dialog offers them.
 */
export function toFormatFilters(
  formats: ReadonlyArray<EXrayExtension>,
  toName: (format: EXrayExtension) => string
): Array<IFileFilter> {
  return formats.map((format: EXrayExtension) => ({ name: toName(format), extensions: [format] }));
}
