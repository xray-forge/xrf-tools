import { Nullable } from "@xrf/types";

import { askToSave } from "@/core/path/native-dialog";
import { TLevelMapExportKind, toLevelMapExportExtension } from "@/tools/level-viewer/lib/map/level-map-export";

/**
 * Opens a save dialog for a level map's export.
 *
 * @param level - Name of the open level, which the file is named after.
 * @param kind - Export format, which sets the file's extension.
 * @returns Path of the file, or null when the dialog was dismissed.
 */
export async function askLevelCaptureExportTarget(level: string, kind: TLevelMapExportKind): Promise<Nullable<string>> {
  const extension: string = toLevelMapExportExtension(kind);

  return askToSave({
    filters: [{ extensions: [extension], name: `${extension.toUpperCase()} image` }],
    start: `map_${level}.${extension}`,
    title: "Export level map",
  });
}
