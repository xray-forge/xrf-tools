import { useInjection } from "@wirestate/react";
import { TextureSource } from "@xrf/ipc/types/xrf-editor-textures";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { FolderIcon } from "@xrf/ui/icons/folder";
import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { ImageIcon } from "@xrf/ui/icons/image";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import {
  IPathTreeItem,
  ITreeNode,
  IUseTreeState,
  IVirtualizedTreeIcons,
  parsePathTree,
  toFileItemId,
  useTreeState,
  VirtualizedTree,
} from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useMemo, useState } from "react";

import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";
import { toPathSearchRow } from "@/core/shell/chrome/EditorSearchableNavList/path-search-row";
import { getTextureSourceKey } from "@/core/textures/lib/texture-identity";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureBadgeFilters } from "@/tools/textures-explorer/components/tree/TextureBadgeFilters";
import {
  countTextureBadges,
  ETextureBadge,
  filterTextureNodes,
  ITextureNode,
  toTextureNodePath,
} from "@/tools/textures-explorer/lib/texture-catalog";
import { TextureCatalogService } from "@/tools/textures-explorer/services/texture-catalog.service";

import { describeEmptyTextureTree } from "./TexturesMenu.utils";
import { TextureTreeLabel } from "./TextureTreeLabel";

/**
 * Icons of the tree, constant so the tree receives the same ones on every render.
 */
const TEXTURE_TREE_ICONS: IVirtualizedTreeIcons = {
  collapsed: <FolderIcon />,
  expanded: <FolderOpenIcon />,
  leaf: <ImageIcon />,
};

/**
 * Renders the label of a row. It is a constant function, so typing in the filter does not render every row again.
 *
 * @param item - Labelled node.
 */
function renderTextureLabel(item: ITreeNode<ITextureNode>): ReactNode {
  return <TextureTreeLabel item={item} />;
}

/**
 * Tree of every texture in the browsed roots. A declared bump pair is folded into the texture that declares it.
 */
export function TexturesMenu({
  "data-testid": dataTestId = "textures-menu",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const catalogService: TextureCatalogService = useInjection(TextureCatalogService);
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);

  const tree: IUseTreeState = useTreeState();
  const { reveal, select } = tree;

  const [badges, setBadges] = useState<ReadonlySet<ETextureBadge>>(() => new Set());

  const nodes: Array<ITextureNode> = catalogService.nodes;

  // Counted over every node, so a chip shows its total while another filter is on.
  const counts: ReadonlyMap<ETextureBadge, number> = useMemo(() => countTextureBadges(nodes), [nodes]);
  const filtered: Array<ITextureNode> = useMemo(() => filterTextureNodes(nodes, badges), [badges, nodes]);

  const items: Array<IPathTreeItem<ITextureNode>> = useMemo(
    () =>
      parsePathTree(
        filtered.map((node: ITextureNode) => ({ path: toTextureNodePath(node), payload: node })),
        LOGICAL_PATH_SEPARATOR
      ),
    [filtered]
  );

  // The open row is found by the source it was opened with. The backend names a loose file by an engine reference,
  // while the listing names it by path.
  const openItemId: Nullable<string> = useMemo(() => {
    const source: Optional<TextureSource> = selectionService.selected.value?.source;

    if (!source) {
      return null;
    }

    const key: string = getTextureSourceKey(source);
    const open: Optional<ITextureNode> = nodes.find((node: ITextureNode) => getTextureSourceKey(node.source) === key);

    return open ? toFileItemId(toTextureNodePath(open)) : null;
  }, [nodes, selectionService.selected.value?.source]);

  const onOpenNode = useCallback(
    (node: ITextureNode) => {
      // The requested row is selected, not the loaded one, so it stays selected when its texture fails to load.
      reveal(toFileItemId(toTextureNodePath(node)));

      void catalogService.select(node.source);
    },
    [reveal, catalogService]
  );

  const onSelectNode = useCallback((item: ITreeNode<ITextureNode>) => select(item.id), [select]);

  const onActivateNode = useCallback(
    (item: ITreeNode<ITextureNode>) => {
      if (item.payload) {
        onOpenNode(item.payload);
      }
    },
    [onOpenNode]
  );

  const toTextureRow = useCallback(
    (node: ITextureNode): IEditorSearchResultRow => toPathSearchRow(toTextureNodePath(node)),
    []
  );

  return (
    <EditorSearchableNavList
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Textures"}
      searchLabel={"Filter textures"}
      resultsLabel={"Texture search results"}
      items={filtered}
      header={<TextureBadgeFilters counts={counts} selected={badges} onChange={setBadges} />}
      toSearchText={toTextureNodePath}
      toRow={toTextureRow}
      onSelect={onOpenNode}
    >
      {items.length ? (
        <VirtualizedTree<ITextureNode>
          ariaLabel={"Textures"}
          icons={TEXTURE_TREE_ICONS}
          items={items}
          expandedIds={tree.expandedIds}
          selectedId={tree.selectedId}
          activeId={openItemId}
          renderLabel={renderTextureLabel}
          onSelect={onSelectNode}
          onActivate={onActivateNode}
          onToggleExpanded={tree.toggleExpanded}
        />
      ) : (
        <EmptyListing label={describeEmptyTextureTree(catalogService.catalog.isLoading, nodes.length, badges.size)} />
      )}
    </EditorSearchableNavList>
  );
}
