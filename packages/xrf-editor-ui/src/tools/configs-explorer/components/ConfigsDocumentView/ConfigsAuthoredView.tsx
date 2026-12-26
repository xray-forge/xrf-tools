import { useInjection } from "@wirestate/react";
import { ConfigsDocument } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxAnchoredFinding, LtxStructureSection } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { ECodeLineMark, ICodeLine, ICodeLineSource, VirtualizedLines } from "@xrf/ui/code/lines";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ReactElement, useCallback, useMemo } from "react";

import { toFindingMarks } from "@/core/ltx/lib/findings";
import { useRevealed } from "@/tools/configs-explorer/components/ConfigsDocumentView/use-revealed";
import { TConfigsReveal } from "@/tools/configs-explorer/lib/reveal";
import { toDocumentLineSource } from "@/tools/configs-explorer/lib/semantic";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";

interface IConfigsAuthoredViewProps extends BaseComponentProps {
  document: ConfigsDocument;
}

/**
 * Open config as written, coloured by its syntax, its resolved parents and includes, and its findings.
 */
export function ConfigsAuthoredView({
  "data-testid": dataTestId = "configs-authored-view",
  document,
}: IConfigsAuthoredViewProps): ReactElement {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const findingsService: ConfigsFindingsService = useInjection(ConfigsFindingsService);

  const revealed: Nullable<TConfigsReveal> = useRevealed();

  // Read as a value, because the root's findings usually arrive after the config opens and must redraw its gutter.
  const found: Nullable<Array<LtxAnchoredFinding>> = findingsService.findings.value;

  // Both sources go through one list, so a line has one mark. `toFindingMarks` keeps only this config's findings.
  const marks: ReadonlyMap<number, ECodeLineMark> = useMemo(
    () => toFindingMarks([...document.findings, ...(found ?? [])], document.text.path),
    [document, found]
  );

  // Lines are built as they are shown, so the largest config opens fast. New marks make a new source over the same
  // text, which keeps the scroll position.
  const source: ICodeLineSource = useMemo(
    () => toDocumentLineSource(document.text.lines, document.structure, marks),
    [document, marks]
  );

  // This view shows the file, so a section is at the line that declares it.
  const revealedLine: Nullable<number> = useMemo(() => {
    if (!revealed) {
      return null;
    }

    return revealed.kind === "line"
      ? revealed.line
      : (document.structure.sections.find((section) => section.name === revealed.section)?.line ?? null);
  }, [document, revealed]);

  // Selects the last header at or above the click, which is the line's section for the engine too. Above the first
  // header there is none.
  const onSelectLine = useCallback(
    (line: ICodeLine) => {
      const holding: Nullable<LtxStructureSection> = document.structure.sections.reduce<Nullable<LtxStructureSection>>(
        (found, section) => (section.line <= line.number ? section : found),
        null
      );

      documentService.selectSection(holding?.name ?? null);
    },
    [document, documentService]
  );

  if (!source.count) {
    return (
      <EmptyState
        data-testid={dataTestId}
        title={"This config is empty"}
        description={`${document.text.path} holds no text, so it declares nothing and adds nothing to whatever includes it.`}
      />
    );
  }

  return (
    <div data-testid={dataTestId} className={"flex min-h-0 min-w-0 grow flex-col"}>
      {documentService.parseError ? (
        <Alert severity={"error"} variant={"outlined"} square>
          {`This config does not parse: ${documentService.parseError}. Its text is shown as written; nothing below ` +
            "reflects what the engine would load."}
        </Alert>
      ) : null}

      <VirtualizedLines
        data-testid={"configs-authored-lines"}
        ariaLabel={`Contents of ${document.text.path}`}
        className={"min-h-0 min-w-0 grow"}
        source={source}
        scrollToLine={revealedLine}
        onSelectLine={onSelectLine}
      />
    </div>
  );
}
