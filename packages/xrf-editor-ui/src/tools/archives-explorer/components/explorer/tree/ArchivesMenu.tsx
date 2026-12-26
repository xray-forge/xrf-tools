import { useInjection } from "@wirestate/react";
import { XrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import {
  ARCHIVED_CAPTION,
  getDirectoryItemPath,
  ITreeNode,
  IUseTreeState,
  toFileItemId,
  TreeRowLabel,
  useTreeState,
  VirtualizedTree,
} from "@xrf/ui/tree";
import { ReactElement, useCallback, useEffect, useMemo } from "react";

import { IArchiveEntry } from "@/core/archive/lib/entry";
import { IArchiveTreeItem, parseTree, toArchiveSelectionItemId } from "@/core/archive/lib/tree";
import { isLooseContainer } from "@/core/assets/lib/container";
import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";
import { toPathSearchRow } from "@/core/shell/chrome/EditorSearchableNavList/path-search-row";
import { ArchivePreviewService } from "@/tools/archives-explorer/services/archive-preview";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

import { ARCHIVE_TREE_ICONS, toSearchText } from "./ArchivesMenu.utils";

/**
 * Searchable tree of the open subject's files. A directory can be selected for extraction.
 */
export function ArchivesMenu({
  "data-testid": dataTestId = "archives-menu",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const archivesService: ArchivesService = useInjection(ArchivesService);
  const previewService: ArchivePreviewService = useInjection(ArchivePreviewService);

  const isWriting: boolean = archivesService.isWriting;
  const files: Array<IArchiveEntry> = archivesService.entries;
  const openItemId: Nullable<string> = toArchiveSelectionItemId(previewService.selection);

  const tree: IUseTreeState = useTreeState();
  const { reveal, select } = tree;

  const items: Array<IArchiveTreeItem> = useMemo(() => parseTree(files, LOGICAL_PATH_SEPARATOR), [files]);

  const onOpenEntry = useCallback(
    (entry: IArchiveEntry) => {
      // The filter opens entries too, so the tree is moved to the row. This happens before the read, so a failed read
      // leaves the row selected for a retry.
      reveal(toFileItemId(entry.name));

      void previewService.selectFile(entry);
    },
    [previewService, reveal]
  );

  // Only entries of a world carry a container. There a row without the caption is a loose file, such as one a mod
  // installed.
  const onRenderArchiveLabel = useCallback((item: ITreeNode<IArchiveEntry>) => {
    const container: Optional<XrayAssetContainer> = item.payload?.container;

    return (
      <TreeRowLabel
        label={item.label}
        caption={container && !isLooseContainer(container) ? ARCHIVED_CAPTION : null}
        captionTitle={"Read from an archive volume"}
      />
    );
  }, []);

  const onSelectItem = useCallback((item: ITreeNode<IArchiveEntry>) => select(item.id), [select]);

  const onActivateItem = useCallback(
    (item: ITreeNode<IArchiveEntry>) => {
      if (item.payload) {
        onOpenEntry(item.payload);

        return;
      }

      const directoryPath: Nullable<string> = getDirectoryItemPath(item.id);

      // The root node gives an empty path, which the backend reads as the whole tree.
      if (directoryPath !== null) {
        previewService.selectDirectory(directoryPath);
      }
    },
    [onOpenEntry, previewService]
  );

  useEffect(() => {
    if (openItemId) {
      reveal(openItemId);
    }
  }, [openItemId, reveal]);

  return (
    <EditorSearchableNavList
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Files"}
      searchLabel={"Filter archive files"}
      placeholder={"Filter files"}
      resultsLabel={"Archive search results"}
      items={files}
      toSearchText={toSearchText}
      toRow={(entry) => toPathSearchRow(entry.name)}
      isActivationDisabled={isWriting}
      onSelect={onOpenEntry}
    >
      {items.length ? (
        <VirtualizedTree<IArchiveEntry>
          ariaLabel={"Archive files"}
          icons={ARCHIVE_TREE_ICONS}
          renderLabel={onRenderArchiveLabel}
          items={items}
          expandedIds={tree.expandedIds}
          selectedId={tree.selectedId}
          activeId={openItemId}
          onSelect={onSelectItem}
          onActivate={onActivateItem}
          onToggleExpanded={tree.toggleExpanded}
        />
      ) : (
        <EmptyListing label={"No archive files found."} />
      )}
    </EditorSearchableNavList>
  );
}
