import { useInjection } from "@wirestate/react";
import { LtxAnchoredFinding } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { IEditorFinding, IEditorFindingLocation } from "@xrf/ui/editor/findings";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { ReactElement, useCallback, useEffect, useMemo } from "react";

import { toFindingMessage, toOrderedFindings } from "@/core/ltx/lib/findings";
import { EditorFindingsPanel } from "@/core/shell/chrome/EditorFindingsPanel";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";

/**
 * Converts a finding to a row of the panel.
 *
 * @param finding - Finding to show.
 * @returns Row with the problem, its place and the location it opens.
 */
function toFinding(finding: LtxAnchoredFinding): IEditorFinding {
  return {
    location: finding.file ? { line: finding.line, path: finding.file } : undefined,
    message: toFindingMessage(finding),
    rule: finding.section ? `${finding.kind}: ${finding.section}` : finding.kind,
    subject: finding.line === null ? finding.file : `${finding.file}:${finding.line}`,
  };
}

/**
 * Panel of the findings of the open config and of its entry point's root.
 */
export function ConfigsFindingsPanel({
  "data-testid": dataTestId = "configs-problems-panel",
}: BaseComponentProps): ReactElement {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const findingsService: ConfigsFindingsService = useInjection(ConfigsFindingsService);

  const entry: Nullable<string> = documentService.entry;
  const found: Nullable<Array<LtxAnchoredFinding>> = findingsService.findings.value;
  const own: Nullable<Array<LtxAnchoredFinding>> = documentService.document.value?.findings ?? null;

  const findings: Array<IEditorFinding> = useMemo(
    // The file's own findings are its parse error and the includes that reach nothing. Verifying the root reports
    // neither, so no finding is listed twice.
    () => toOrderedFindings([...(found ?? []), ...(own ?? [])]).map(toFinding),
    [found, own]
  );

  // Opens the config the finding names, which is usually not the open one.
  const onSelect = useCallback(
    (location: IEditorFindingLocation) => void documentService.openAt(location.path, location.line ?? 1),
    [documentService]
  );

  // The root is verified only when this panel is shown.
  useEffect(() => {
    if (entry) {
      void findingsService.open(entry);
    }
  }, [entry, findingsService]);

  if (findingsService.findings.isFailed) {
    return (
      <ErrorState
        data-testid={dataTestId}
        title={"Cannot verify this root"}
        description={findingsService.findings.error?.message ?? "The verification failed."}
        onRetry={() => void (entry && findingsService.open(entry))}
      />
    );
  }

  if (entry && findingsService.findings.isLoading) {
    return <DelayedProgress data-testid={dataTestId} />;
  }

  return (
    <EditorFindingsPanel
      data-testid={dataTestId}
      findings={findings}
      emptyDescription={
        entry
          ? `${entry} resolves with nothing to report.`
          : "Nothing resolves this config, so there is no root to check it against."
      }
      onSelect={onSelect}
    />
  );
}
