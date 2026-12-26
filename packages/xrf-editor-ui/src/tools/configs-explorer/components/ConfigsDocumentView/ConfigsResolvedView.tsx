import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { LtxResolvedIndexEntry } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { ICodeLine, ICodeLineRange, ICodeLineSource, VirtualizedLines } from "@xrf/ui/code/lines";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { ReactElement, useCallback, useMemo } from "react";

import { useRevealed } from "@/tools/configs-explorer/components/ConfigsDocumentView/use-revealed";
import { IResolvedLayout, toResolvedLayout } from "@/tools/configs-explorer/lib/resolved";
import { TConfigsReveal } from "@/tools/configs-explorer/lib/reveal";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";

/**
 * Resolved sections of the open config's entry point, with the origin of every value.
 */
export function ConfigsResolvedView({
  "data-testid": dataTestId = "configs-resolved-view",
}: BaseComponentProps): ReactElement {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const resolvedService: ConfigsResolvedService = useInjection(ConfigsResolvedService);

  const narrowedTo: Nullable<string> = resolvedService.narrowedTo;
  const revealed: Nullable<TConfigsReveal> = useRevealed();

  // Read so that each landed page renders this view again. The map of bodies is mutated in place, because copying up to
  // 11,870 entries per page would cost more than the reads.
  const revision: number = resolvedService.revision;
  const visibleSections: ReadonlyArray<LtxResolvedIndexEntry> = resolvedService.visibleSections;

  // Built from the index alone: a landed page changes the text of lines, never their place, and the document can have
  // half a million of them.
  const layout: IResolvedLayout = useMemo(() => toResolvedLayout(visibleSections), [visibleSections]);

  // A new source over the same layout for each landed page, which redraws the visible lines.
  const source: ICodeLineSource = useMemo(() => {
    // The only sign that the map changed, since it is mutated in place.
    void revision;

    return layout.toSource(resolvedService.sections);
  }, [layout, resolvedService, revision]);

  const onVisibleRangeChange = useCallback(
    (range: ICodeLineRange) => void resolvedService.request(layout.getSectionsInRange(range.firstLine, range.lastLine)),
    [layout, resolvedService]
  );

  // Selects the section of the clicked line; the blank line after a section belongs to it.
  const onSelectLine = useCallback(
    (line: ICodeLine) => documentService.selectSection(layout.getSectionsInRange(line.number, line.number)[0] ?? null),
    [documentService, layout]
  );

  if (resolvedService.index.isFailed) {
    return (
      <ErrorState
        data-testid={dataTestId}
        title={"Cannot resolve this config"}
        description={resolvedService.index.error?.message ?? "The resolution failed."}
        onRetry={() => void (resolvedService.entry && resolvedService.open(resolvedService.entry))}
      />
    );
  }

  if (!resolvedService.isReady) {
    return <DelayedProgress data-testid={dataTestId} />;
  }

  const showAll: ReactElement = (
    <Button size={"small"} onClick={() => resolvedService.narrowTo(null)}>
      Show all
    </Button>
  );

  if (!visibleSections.length) {
    return (
      <EmptyState
        data-testid={dataTestId}
        title={narrowedTo ? "This config declares no sections" : "This entry point resolves to nothing"}
        description={
          narrowedTo
            ? `${narrowedTo} contributes no sections of its own to ${resolvedService.entry ?? "its entry point"}. ` +
              "A config that only includes others reads this way, and so does one whose sections a patch deleted."
            : `${resolvedService.entry ?? "This entry point"} holds no sections once resolved.`
        }
        action={narrowedTo ? showAll : undefined}
      />
    );
  }

  return (
    <div data-testid={dataTestId} className={"flex min-h-0 min-w-0 grow flex-col"}>
      {narrowedTo ? (
        <Alert severity={"info"} variant={"outlined"} square action={showAll}>
          {`Showing the ${formatCount(visibleSections.length)} section(s) this config declares, resolved through ` +
            `${resolvedService.entry ?? "its entry point"}.`}
        </Alert>
      ) : null}

      <VirtualizedLines
        data-testid={"configs-resolved-lines"}
        ariaLabel={`Resolved sections of ${resolvedService.entry ?? "this config"}`}
        className={"min-h-0 min-w-0 grow"}
        source={source}
        // Only a section can be revealed: this document has no lines of any file, so a finding opens the authored view.
        scrollToLine={revealed?.kind === "section" ? layout.getSectionLine(revealed.section) : null}
        onSelectLine={onSelectLine}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    </div>
  );
}
