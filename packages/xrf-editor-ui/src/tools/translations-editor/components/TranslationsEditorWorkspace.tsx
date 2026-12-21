import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { TranslationFinding, TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { EditorToolbarLocation } from "@xrf/ui/editor/toolbar";
import { ReportProblemIcon } from "@xrf/ui/icons/report-problem";
import { ReactElement, useCallback, useMemo } from "react";

import { describeRoots } from "@/core/assets/lib/roots";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { useToolBusy, useToolDocument } from "@/core/shell/lifecycle";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";
import { TranslationsSaveService } from "@/tools/translations-editor/services/translations-save";

import { TranslationsEditorActions } from "./editor/TranslationsEditorActions";
import { TranslationsFindingsPanel } from "./editor/TranslationsFindingsPanel";
import { TranslationsTableView } from "./editor/TranslationsTableView";

export function TranslationsEditorWorkspace(): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);

  const translationsService: TranslationsService = useInjection(TranslationsService);
  const documentService: TranslationsDocumentService = useInjection(TranslationsDocumentService);
  const saveService: TranslationsSaveService = useInjection(TranslationsSaveService);

  const project: Nullable<TranslationProjectDescriptor> = translationsService.project.value;
  const fileCount: number = Object.keys(project?.files ?? {}).length;
  const changedCount: number = documentService.changedFiles.length;

  const findings: ReadonlyArray<TranslationFinding> = useMemo(() => project?.findings ?? [], [project]);

  const onClose = useCallback(async () => {
    log.info("Closing translations");

    await translationsService.close();
  }, [log, translationsService]);

  useShellPanels(
    () => [
      {
        icon: <ReportProblemIcon />,
        id: "problems",
        // Opened when there is something to read: a reader that reports rather than refuses is only
        // useful if what it reports is in front of you.
        isOpenByDefault: findings.length > 0,
        label: "Problems",
        render: () => <TranslationsFindingsPanel findings={findings} />,
        side: "right",
      },
    ],
    [findings]
  );

  useShellStatus([
    `${formatCount(fileCount)} ${fileCount === 1 ? "file" : "files"}`,
    `${formatCount(project?.languages.length ?? 0)} languages`,
    ...(changedCount ? [`${formatCount(changedCount)} unsaved`] : []),
    ...(findings.length ? [`${formatCount(findings.length)} problems`] : []),
  ]);

  useToolBusy(translationsService.project.isLoading);

  useToolDocument(saveService.published);

  return (
    <EditorLayout
      toolbar={
        <EditorToolbar
          subtitle={project ? <EditorToolbarLocation location={{ path: describeRoots(project.roots) }} /> : null}
          actions={<TranslationsEditorActions />}
          onBack={onClose}
        />
      }
    >
      <TranslationsTableView />
    </EditorLayout>
  );
}
