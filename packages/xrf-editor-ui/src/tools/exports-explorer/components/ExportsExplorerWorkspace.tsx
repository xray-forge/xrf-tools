import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { ExternDescriptor, ExternsProject } from "@xrf/ipc/types/xrf-externs";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { EditorToolbarLocation } from "@xrf/ui/editor/toolbar";
import { Alert } from "@xrf/ui/feedback";
import { ListAltIcon } from "@xrf/ui/icons/list-alt";
import { RefreshIcon } from "@xrf/ui/icons/refresh";
import { ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { useToolBusy } from "@/core/shell/lifecycle";
import { ExportsService } from "@/tools/exports-explorer/services/exports.service";

import { groupExports, IExportGroup } from "./explorer/exports/exports-groups";
import { ExportsMenu } from "./explorer/exports/ExportsMenu";
import { ExportsViewer } from "./explorer/exports/ExportsViewer";
import { ExportsSaveAction } from "./explorer/ExportsSaveAction";

export function ExportsExplorerWorkspace(): ReactElement {
  const exportsService: ExportsService = useInjection(ExportsService);

  const [selectedName, setSelectedName] = useState<Nullable<string>>(null);

  const project: Nullable<ExternsProject> = exportsService.project.value;
  const declarations: Array<ExternDescriptor> = useMemo(() => project?.declarations ?? [], [project?.declarations]);
  const groups: Array<IExportGroup> = useMemo(() => groupExports(declarations), [declarations]);
  const selectedDeclaration: Nullable<ExternDescriptor> =
    declarations.find((declaration: ExternDescriptor) => declaration.name === selectedName) ?? null;
  const isBusy: boolean = exportsService.project.isLoading || exportsService.manifest.isLoading;

  const onSelect = useCallback((name: string): void => setSelectedName(name), []);

  const onDeselect = useCallback((): void => setSelectedName(null), []);

  const onRefresh = useCallback((): void => {
    void exportsService.refresh();
  }, [exportsService]);

  // Closing does not navigate: the tool shows its own picker again once nothing is open.
  const onClose = useCallback((): void => {
    void exportsService.close();
  }, [exportsService]);

  useEffect(() => {
    if (selectedName && !selectedDeclaration) {
      setSelectedName(null);
    }
  }, [selectedDeclaration, selectedName]);

  useShellPanels(
    () => [
      {
        icon: <ListAltIcon />,
        id: "declarations",
        isOpenByDefault: true,
        label: "Declarations",
        render: () => (
          <ExportsMenu declarations={declarations} groups={groups} selectedName={selectedName} onSelect={onSelect} />
        ),
        side: "left",
      },
    ],
    [declarations, groups, onSelect, selectedName]
  );

  useToolBusy(isBusy);
  useShellStatus([
    `${formatCount(declarations.length)} ${declarations.length === 1 ? "export" : "exports"}`,
    `${formatCount(groups.length)} ${groups.length === 1 ? "group" : "groups"}`,
    ...(exportsService.project.isLoading ? ["Refreshing"] : []),
  ]);

  return (
    <EditorLayout
      toolbar={
        <EditorToolbar
          subtitle={project?.root ? <EditorToolbarLocation location={{ path: project.root }} /> : null}
          actions={
            <>
              <ExportsSaveAction isDisabled={isBusy} />

              <EditorIconAction
                label={"Refresh exports"}
                description={"Refresh exports"}
                icon={<RefreshIcon />}
                isDisabled={isBusy}
                onClick={onRefresh}
              />
            </>
          }
          onBack={onClose}
        />
      }
      banner={
        exportsService.project.error ? (
          <Alert severity={"error"}>Could not refresh exports: {exportsService.project.error.message}</Alert>
        ) : null
      }
    >
      <ExportsViewer declaration={selectedDeclaration} exportCount={declarations.length} onDeselect={onDeselect} />
    </EditorLayout>
  );
}
