import { useInjection } from "@wirestate/react";
import { EMPTY_SET } from "@xrf/collections";
import { LtxFileStructure } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import { ITreeNode, VirtualizedTree } from "@xrf/ui/tree";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { EditorSearchHeader } from "@/core/shell/chrome/EditorSearchHeader";
import { noop } from "@/lib/callbacks/noop";
import { ConfigsDocumentService, EConfigsDocumentMode } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";

import {
  filterConfigsIndex,
  isListConfig,
  TConfigsIndexRow,
  toAuthoredIndex,
  toResolvedIndex,
} from "./configs-index-rows";

/**
 * Panel listing the sections of the open document, or the entries of a list config, to jump to.
 */
export function ConfigsSectionsPanel({
  "data-testid": dataTestId = "configs-sections-panel",
}: BaseComponentProps): ReactElement {
  const documentService: ConfigsDocumentService = useInjection(ConfigsDocumentService);
  const resolvedService: ConfigsResolvedService = useInjection(ConfigsResolvedService);

  const [filter, setFilter] = useState<string>("");

  const isResolved: boolean = documentService.mode === EConfigsDocumentMode.RESOLVED;
  const structure: Nullable<LtxFileStructure> = documentService.document.value?.structure ?? null;

  // Decides whether the labels say entries or sections.
  const isList: boolean = !isResolved && isListConfig(structure);

  // The rows come from the view shown: the resolved index, or the file as parsed.
  const items: Array<ITreeNode<TConfigsIndexRow>> = useMemo(
    () =>
      filterConfigsIndex(
        isResolved ? toResolvedIndex(resolvedService.visibleSections) : toAuthoredIndex(structure),
        filter
      ),
    [filter, isResolved, resolvedService.visibleSections, structure]
  );

  const onSelect = useCallback(
    (item: ITreeNode<TConfigsIndexRow>) => {
      const row: Nullable<TConfigsIndexRow> = item.payload ?? null;

      if (!row) {
        return;
      }

      // Revealing a section also selects it for the Scheme panel. An entry belongs to no section, so it opens at its
      // line and selects nothing.
      if (row.kind === "section") {
        documentService.revealSection(row.name);
      } else if (documentService.selected) {
        void documentService.openAt(documentService.selected, row.line);
      }
    },
    [documentService]
  );

  return (
    <div data-testid={dataTestId} className={"flex h-full min-h-0 flex-col"}>
      <EditorSearchHeader
        title={isList ? "Entries" : "Sections"}
        count={items.length}
        query={filter}
        placeholder={isList ? "Filter entries" : "Filter sections"}
        ariaLabel={isList ? "Filter entries" : "Filter sections"}
        onClear={() => setFilter("")}
        onQueryChange={setFilter}
      />

      {items.length ? (
        <div className={"min-h-0 grow"}>
          <VirtualizedTree<TConfigsIndexRow>
            ariaLabel={isList ? "Entries" : "Sections"}
            className={"h-full"}
            items={items}
            expandedIds={EMPTY_SET}
            selectedId={null}
            onToggleExpanded={noop}
            onSelect={onSelect}
            onActivate={onSelect}
          />
        </div>
      ) : (
        <EmptyListing
          label={filter ? `No ${isList ? "entry" : "section"} matches that.` : "This document declares no sections."}
        />
      )}
    </div>
  );
}
