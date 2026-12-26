import { Nullable } from "@xrf/types";
import { useCallback } from "react";

import {
  ARCHIVE_CONFIG_EXPORT_FILTERS,
  ARCHIVE_CONFIG_EXTENSIONS,
  withArchiveConfigExtension,
} from "@/core/archive/lib/config-format";
import { IArchiveConfigEditor } from "@/core/archive/services/archive-config-editor.service";
import { IFileFilter } from "@/core/path/file-filters";
import { askToOpen, askToSave } from "@/core/path/native-dialog";

/**
 * Creates the filter of the open dialog: one entry with every format, so all configurations show at once.
 *
 * @param noun - Name of the configuration, such as "packing configuration".
 */
function toImportFilters(noun: string): Array<IFileFilter> {
  return [{ name: noun.charAt(0).toUpperCase() + noun.slice(1), extensions: [...ARCHIVE_CONFIG_EXTENSIONS] }];
}

export interface IArchiveConfigFileOptions {
  editor: IArchiveConfigEditor;
}

export interface IArchiveConfigFile {
  /** Asks for a configuration file and imports it; does nothing when the dialog is dismissed. */
  askToImport: () => Promise<void>;
  /** Asks for a path and exports the open configuration to it; does nothing when the dialog is dismissed. */
  askToExport: () => Promise<void>;
}

/**
 * Provides the import and export dialogs of an archive configuration, opened at the file last read or written.
 *
 * The editor is not busy while a dialog is open.
 */
export function useArchiveConfigFile({ editor }: IArchiveConfigFileOptions): IArchiveConfigFile {
  const askToImport = useCallback(async () => {
    const selected: Nullable<string> = await askToOpen({
      title: `Import ${editor.noun}`,
      start: editor.configPath,
      filters: toImportFilters(editor.noun),
    });

    if (selected) {
      await editor.importConfig(selected);
    }
  }, [editor]);

  const askToExport = useCallback(async () => {
    const selected: Nullable<string> = await askToSave({
      title: `Export ${editor.noun}`,
      start: editor.configPath,
      filters: ARCHIVE_CONFIG_EXPORT_FILTERS,
    });

    if (selected) {
      await editor.exportConfig(withArchiveConfigExtension(selected));
    }
  }, [editor]);

  return { askToImport, askToExport };
}
