import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { SYSTEM_LTX_LOGICAL_PATH } from "@xrf/ipc/types/xrf-ltx";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ITreeNode, IUseTreeState, TreeRowLabel, useTreeState, VirtualizedTree } from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useEffect, useMemo } from "react";

import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";
import { EquipmentSpriteIcon } from "@/core/sprite-equipment/components/EquipmentSpriteIcon";
import { IVisualItem, toVisualItemTree } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualItemsService } from "@/tools/visuals-explorer/services/visual-items";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

/** A light tile for every icon, whose dark half would be lost on the panel itself. */
const THUMBNAIL_CLASS_NAME: string = "h-9 w-16 shrink-0 rounded-control bg-viewport-backdrop-grey";

/** Height of a row in pixels: the tile, and room between it and the next. */
const ROW_HEIGHT: number = 44;

/** What the panel says while it lists nothing. */
function toEmptyLabel(itemsService: VisualItemsService, isBrowsing: boolean): string {
  const { error, isLoading, value } = itemsService.sheet;

  if (!isBrowsing) {
    return "No folder open. Open one to list the items its configs declare.";
  }

  if (error) {
    return `The items could not be read: ${error.message}`;
  }

  if (isLoading || !value) {
    return "Reading the configs…";
  }

  return value.configError
    ? `No ${SYSTEM_LTX_LOGICAL_PATH} could be read here. Open the folder with a gamedata that has the configs in ` +
        `"Also search in". ${value.configError}`
    : "The configs place no item with a model on the inventory sheet.";
}

/**
 * Every item of the browsed roots' configs by kind, each with its icon from the inventory sheet; opening one shows its
 * model as the icon it is to have.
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

  const { item: shown, items, picture } = itemsService;
  const browsedId: Nullable<SessionId> = browseService.roots.sessionId;

  const nodes: Array<ITreeNode<IVisualItem>> = useMemo(() => toVisualItemTree(items), [items]);

  const onOpen = useCallback(
    (item: IVisualItem) => {
      select(item.sprite.section);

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
          <EquipmentSpriteIcon className={THUMBNAIL_CLASS_NAME} sheet={picture} sprite={node.payload.sprite} />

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
    [picture]
  );

  const toSearchText = useCallback((item: IVisualItem): string => item.sprite.section, []);

  const toRow = useCallback(
    (item: IVisualItem): IEditorSearchResultRow => ({
      description: item.visual,
      icon: <EquipmentSpriteIcon className={THUMBNAIL_CLASS_NAME} sheet={picture} sprite={item.sprite} />,
      id: item.sprite.section,
      label: item.sprite.section,
    }),
    [picture]
  );

  // Read once the panel is on screen rather than with the folder: most folders are opened to look at models, and the
  // configs of a whole game take a moment.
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
          activeId={shown?.sprite.section ?? null}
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
