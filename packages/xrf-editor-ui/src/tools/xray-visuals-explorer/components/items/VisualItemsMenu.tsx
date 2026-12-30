import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ITreeNode, IUseTreeState, TreeRowLabel, useTreeState, VirtualizedTree } from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useEffect, useMemo } from "react";

import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";
import { IVisualItem, toVisualItemTree } from "@/tools/xray-visuals-explorer/lib/items/visual-items";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

import { VisualItemIcon } from "./VisualItemIcon";

/**
 * Classes of an icon tile. It is light, since the dark parts of an icon would not show on the panel.
 */
const THUMBNAIL_CLASS_NAME: string = "h-9 w-16 shrink-0 rounded-control bg-viewport-backdrop-grey";

/**
 * Height of a row in CSS pixels: the tile and the gap to the next one.
 */
const ROW_HEIGHT: number = 44;

/**
 * Returns the text shown while no items are listed.
 */
function toEmptyLabel(itemsService: VisualItemsService, isBrowsing: boolean): string {
  const { error, isLoading, value } = itemsService.list;

  if (!isBrowsing) {
    return "No folder open. Open one to list the items its configs declare.";
  }

  if (error) {
    return (
      `No items could be read here. Where the configs lie in another gamedata, open the folder with it in "Also search ` +
      `in". ${error.message}`
    );
  }

  if (isLoading || !value) {
    return "Reading the configs…";
  }

  return "The configs declare no item with an icon and a model.";
}

/**
 * Panel of the items the browsed configs declare, by category, each with its current icon. Opening an item shows its
 * model in the icon view.
 */
export function VisualItemsMenu({
  "data-testid": dataTestId = "visual-items-menu",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const browseService: VisualsBrowseService = useInjection(VisualsBrowseService);
  const itemsService: VisualItemsService = useInjection(VisualItemsService);

  const tree: IUseTreeState = useTreeState();
  const { select } = tree;

  const { item: shown, items } = itemsService;
  const browsedId: Nullable<SessionId> = browseService.roots.sessionId;

  const nodes: Array<ITreeNode<IVisualItem>> = useMemo(() => toVisualItemTree(items), [items]);

  const onOpen = useCallback(
    (item: IVisualItem) => {
      select(item.section);

      void itemsService.open(item);
    },
    [itemsService, select]
  );

  const onSelect = useCallback((node: ITreeNode<IVisualItem>) => select(node.id), [select]);

  const onActivate = useCallback(
    (node: ITreeNode<IVisualItem>) => {
      if (node.payload) {
        onOpen(node.payload);
      }
    },
    [onOpen]
  );

  const renderLabel = useCallback(
    (node: ITreeNode<IVisualItem>): ReactNode =>
      node.payload ? (
        <div className={"flex min-w-0 items-center gap-2"}>
          <VisualItemIcon className={THUMBNAIL_CLASS_NAME} item={node.payload} />

          <div className={"min-w-0 truncate"}>
            <TreeRowLabel
              label={node.label}
              caption={node.payload.isModelFound ? null : "no model"}
              captionTitle={`${node.payload.visual} is not in the opened folder`}
            />
          </div>
        </div>
      ) : (
        <TreeRowLabel label={node.label} caption={formatCount(node.children?.length ?? 0)} captionTitle={"Items"} />
      ),
    []
  );

  const toSearchText = useCallback((item: IVisualItem): string => item.section, []);

  const toRow = useCallback(
    (item: IVisualItem): IEditorSearchResultRow => ({
      description: item.visual,
      icon: <VisualItemIcon className={THUMBNAIL_CLASS_NAME} item={item} />,
      id: item.section,
      label: item.section,
    }),
    []
  );

  // Read when the panel is shown, not when the folder opens, since reading the configs of a whole game takes a moment.
  useEffect(() => {
    void itemsService.read();
  }, [browsedId, itemsService]);

  return (
    <EditorSearchableNavList<IVisualItem>
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Items"}
      searchLabel={"Filter items"}
      resultsLabel={"Item search results"}
      items={items}
      toSearchText={toSearchText}
      toRow={toRow}
      onSelect={onOpen}
    >
      {nodes.length ? (
        <VirtualizedTree<IVisualItem>
          ariaLabel={"Items"}
          rowHeight={ROW_HEIGHT}
          items={nodes}
          expandedIds={tree.expandedIds}
          selectedId={tree.selectedId}
          activeId={shown?.section ?? null}
          renderLabel={renderLabel}
          onSelect={onSelect}
          onActivate={onActivate}
          onToggleExpanded={tree.toggleExpanded}
        />
      ) : (
        <EditorPanelEmpty label={toEmptyLabel(itemsService, browseService.isBrowsing)} />
      )}
    </EditorSearchableNavList>
  );
}
