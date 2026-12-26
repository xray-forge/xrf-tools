import { TuneIcon } from "@xrf/ui/icons/tune";

import {
  ARCHIVE_CONFIG_SECTIONS_LABEL,
  ArchiveConfigSectionsMenu,
  IArchiveConfigSection,
} from "@/core/archive/components/config-editor/ArchiveConfigSectionsMenu";
import { IArchiveConfigEditor } from "@/core/archive/services/archive-config-editor.service";
import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { useToolBusy, useToolDocument } from "@/core/shell/lifecycle";

export interface IArchiveConfigEditorShellOptions<TSection extends string> {
  editor: IArchiveConfigEditor<TSection>;
  /** Id of the sections panel in the shell. */
  panelId: string;
  /** Sections in the order they are edited. Pass a module constant: a new array registers the panel again. */
  sections: ReadonlyArray<IArchiveConfigSection<TSection>>;
  /** Whether configuration I/O or a run is in progress, which keeps the tool open. */
  isBusy: boolean;
  /** Status bar entries for the last run, after the configuration's name and state. */
  resultStatus: ReadonlyArray<string>;
}

/**
 * Publishes an archive configuration editor to the shell: the sections panel, the status bar, the busy state and the
 * document.
 *
 * Leaving with unsaved edits offers Save, which asks for a path when the configuration has no file yet.
 */
export function useArchiveConfigEditorShell<TSection extends string>({
  editor,
  panelId,
  sections,
  isBusy,
  resultStatus,
}: IArchiveConfigEditorShellOptions<TSection>): void {
  // The menu reads the open section from the editor, so the panel registers once.
  useShellPanels(
    () => [
      {
        icon: <TuneIcon />,
        id: panelId,
        isOpenByDefault: true,
        label: ARCHIVE_CONFIG_SECTIONS_LABEL,
        render: () => <ArchiveConfigSectionsMenu editor={editor} sections={sections} />,
        side: "left",
      },
    ],
    [editor, panelId, sections]
  );

  useShellStatus([
    editor.configName ?? "no configuration",
    ...(editor.published.unsavedCount ? ["unsaved changes"] : []),
    ...resultStatus,
  ]);

  useToolBusy(isBusy);

  useToolDocument(editor.published);
}
