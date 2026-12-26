import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { ConfigsProjectDescriptor } from "@xrf/ipc/types/xrf-editor-configs";
import { Nullable } from "@xrf/types";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { EditorToolbarLocation } from "@xrf/ui/editor/toolbar";
import { EditorViewToggle } from "@xrf/ui/editor/view-toggle";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { ReactElement, useCallback, useEffect, useMemo } from "react";

import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { ConfigsDocumentView } from "@/tools/configs-explorer/components/ConfigsDocumentView";
import { ConfigsDocumentService, EConfigsDocumentMode } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";

import { CONFIGS_EXPLORER_PANELS } from "./panels";

/**
 * Open configs project: its panels and the selected config.
 */
export function ConfigsExplorerWorkspace({
  "data-testid": dataTestId = "configs-explorer-workspace",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const projectService: ConfigsProjectService = useInjection(ConfigsProjectService);
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const resolvedService: ConfigsResolvedService = useInjection(ConfigsResolvedService);

  const project: Nullable<ConfigsProjectDescriptor> = projectService.project.value;

  const selected: Nullable<string> = documentService.selected;
  const entry: Nullable<string> = documentService.entry;
  const isResolved: boolean = documentService.mode === EConfigsDocumentMode.RESOLVED;

  const onDeselect = useCallback(() => documentService.clear(), [documentService]);

  // The search covers the whole project, so it is kept here; the find service clears it when the project closes.
  const onBack = useCallback(() => {
    onDeselect();

    void projectService.close();
  }, [onDeselect, projectService]);

  const onToggleMode = useCallback(
    () => documentService.setMode(isResolved ? EConfigsDocumentMode.AUTHORED : EConfigsDocumentMode.RESOLVED),
    [documentService, isResolved]
  );

  // Resolved on entering the view, not on opening the file: an installation's root takes seconds, and most configs are
  // only read as written.
  useEffect(() => {
    if (isResolved && entry) {
      void resolvedService.open(entry);
    }
  }, [entry, isResolved, resolvedService]);

  // An included config opens narrowed to the sections it declares, since its entry point can resolve to thousands. An
  // entry point is not narrowed.
  useEffect(() => {
    resolvedService.narrowTo(selected && selected !== entry ? selected : null);
  }, [entry, resolvedService, selected]);

  useShellPanels(() => CONFIGS_EXPLORER_PANELS, []);

  useShellStatus(
    useMemo(
      () =>
        project
          ? [
              `${formatCount(project.inventory.files.length)} configs`,
              project.isDltx ? "dltx" : "ltx",
              ...(project.declaredSchemes.length ? [`${formatCount(project.declaredSchemes.length)} schemes`] : []),
            ]
          : [],
      [project]
    )
  );

  return (
    <EditorLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      toolbar={
        <EditorToolbar
          subtitle={project ? <EditorToolbarLocation location={{ path: project.root }} /> : undefined}
          actions={
            <EditorViewToggle
              label={"Resolved"}
              description={
                isResolved
                  ? `Showing what ${entry ?? "this config"} resolves to`
                  : "Show what this config resolves to, with every value's origin"
              }
              icon={<AccountTreeIcon />}
              isOn={isResolved}
              // A config that no entry point reaches cannot be resolved; under a patch dialect it is an attachment.
              isDisabled={!entry}
              unavailableTitle={selected && !entry ? "No entry point resolves this config" : undefined}
              onToggle={onToggleMode}
            />
          }
          onBack={onBack}
        />
      }
    >
      <ConfigsDocumentView onDeselect={onDeselect} />
    </EditorLayout>
  );
}
