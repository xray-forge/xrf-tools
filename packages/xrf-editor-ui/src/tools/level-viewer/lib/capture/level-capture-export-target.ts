import { Nullable } from "@xrf/types";

import { askToSave } from "@/core/path/native-dialog";
import { TLevelMapExportKind, toLevelMapExportExtension } from "@/tools/level-viewer/lib/map/level-map-export";

/**
 * Asks where a level map's export goes.
 *
 * @param level - The open level's name, which the file is named after.
 * @param kind - What the map is exported as, which decides the file's extension.
 * @returns The file, as the save dialog answers, or null where it was dismissed.
 */
export async function askLevelCaptureExportTarget(level: string, kind: TLevelMapExportKind): Promise<Nullable<string>> {
  const extension: string = toLevelMapExportExtension(kind);

  return askToSave({
    filters: [{ extensions: [extension], name: `${extension.toUpperCase()} image` }],
    start: `map_${level}.${extension}`,
    title: "Export level map",
  });
}
