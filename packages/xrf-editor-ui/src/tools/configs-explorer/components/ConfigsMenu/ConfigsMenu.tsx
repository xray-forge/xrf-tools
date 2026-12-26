import { LtxInventoryFile } from "@xrf/ipc/types/xrf-ltx-inspect";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import {
  ARCHIVED_CAPTION,
  IPathTreeItem,
  ITreeNode,
  IUseTreeState,
  parsePathTree,
  toFileItemId,
  TreeRowLabel,
  useTreeState,
  VirtualizedTree,
} from "@xrf/ui/tree";
import { ReactElement, useCallback, useEffect, useMemo } from "react";

import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";
import { toPathSearchRow } from "@/core/shell/chrome/EditorSearchableNavList/path-search-row";

import { CONFIG_TREE_ICONS, decorateConfigIcon } from "./ConfigsMenu.utils";

interface IConfigsMenuProps extends BaseComponentProps {
  files: ReadonlyArray<LtxInventoryFile>;
  /** Open config, also when a panel other than this tree opened it. */
  selected: Nullable<string>;
  onOpen: (path: string) => void;
}

/**
 * Project tree of configs, each tinted by its role in the project.
 */
export function ConfigsMenu({
  "data-testid": dataTestId = "configs-menu",
  id,
  className,
  files,
  selected,
  onOpen,
}: IConfigsMenuProps): ReactElement {
  const tree: IUseTreeState = useTreeState();
  const openItemId: Nullable<string> = selected ? toFileItemId(selected) : null;
  const { reveal, select } = tree;

  const items: Array<IPathTreeItem<LtxInventoryFile>> = useMemo(
    () =>
      parsePathTree(
        files.map((file: LtxInventoryFile) => ({ path: file.path, payload: file })),
        LOGICAL_PATH_SEPARATOR
      ),
    [files]
  );

  // The caption marks archived configs; the icon's tint shows the role.
  const onRenderConfigLabel = useCallback(
    (item: ITreeNode<LtxInventoryFile>) => (
      <TreeRowLabel
        label={item.label}
        caption={item.payload && !item.payload.isPhysical ? ARCHIVED_CAPTION : null}
        captionTitle={"Read from an archive volume; nothing can write to it in place"}
      />
    ),
    []
  );

  const onSelectNode = useCallback((item: ITreeNode<LtxInventoryFile>) => select(item.id), [select]);

  const onActivateNode = useCallback(
    (item: ITreeNode<LtxInventoryFile>) => {
      if (item.payload) {
        onOpen(item.payload.path);
      }
    },
    [onOpen]
  );

  const onOpenFile = useCallback((file: LtxInventoryFile) => onOpen(file.path), [onOpen]);

  const toConfigSearchText = useCallback((file: LtxInventoryFile): string => file.path, []);

  const toConfigRow = useCallback((file: LtxInventoryFile): IEditorSearchResultRow => toPathSearchRow(file.path), []);

  useEffect(() => {
    if (openItemId) {
      reveal(openItemId);
    }
  }, [openItemId, reveal]);

  return (
    <EditorSearchableNavList<LtxInventoryFile>
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Configs"}
      searchLabel={"Filter configs"}
      resultsLabel={"Config search results"}
      items={files}
      toSearchText={toConfigSearchText}
      toRow={toConfigRow}
      onSelect={onOpenFile}
    >
      {items.length ? (
        <VirtualizedTree<LtxInventoryFile>
          ariaLabel={"Configs"}
          icons={CONFIG_TREE_ICONS}
          decorateIcon={decorateConfigIcon}
          items={items}
          expandedIds={tree.expandedIds}
          selectedId={tree.selectedId}
          activeId={openItemId}
          renderLabel={onRenderConfigLabel}
          onToggleExpanded={tree.toggleExpanded}
          onSelect={onSelectNode}
          onActivate={onActivateNode}
        />
      ) : (
        <EmptyListing label={"This project holds no configs."} />
      )}
    </EditorSearchableNavList>
  );
}
