import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { Nullable } from "@xrf/types";
import { EditorFilterInput } from "@xrf/ui/editor/filter-input";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { EditorSearchableNavList, IEditorSearchableNavListHeading } from "@xrf/ui/editor/searchable-nav-list";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ITreeNode, IUseTreeState, TreeRowLabel, useTreeState, VirtualizedTree } from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useEffect, useMemo } from "react";

import {
  describeEquipmentDraftSlot,
  IEquipmentDraftSlot,
  NOTEWORTHY_EQUIPMENT_DRAFT_GROUPS,
  toEquipmentDraftGroup,
  toEquipmentDraftTree,
} from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";

import { EquipmentDraftSlotDetails } from "./EquipmentDraftSlotDetails";
import { EquipmentDraftSlotPictures } from "./EquipmentDraftSlotPictures";

const THUMBNAIL_CLASS_NAME: string = "h-9 w-14 shrink-0";

/** Height of a row in pixels: the pictures, and room between them and the next. */
const ROW_HEIGHT: number = 44;

function toSearchText({ picture }: IEquipmentDraftSlot): string {
  return picture.sections.join(" ");
}

/** The filter alone, as the panel around the list is headed already. */
function renderHeading({ count, title: _title, ...field }: IEditorSearchableNavListHeading): ReactElement {
  return (
    <div className={"border-b border-divider px-panel-content py-2"}>
      <EditorFilterInput {...field} placeholder={`Filter ${formatCount(count)} slots`} />
    </div>
  );
}

/**
 * Every slot of the new sheet by what became of it, what is worth a look first; picking one shows it on the sheet.
 */
export function EquipmentDraftSlots({
  "data-testid": dataTestId = "equipment-draft-slots",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  const { selectedSlot, slots } = viewService;
  const { expand, expandedIds, toggleExpanded }: IUseTreeState = useTreeState({
    initialExpandedIds: NOTEWORTHY_EQUIPMENT_DRAFT_GROUPS,
  });

  const nodes: Array<ITreeNode<IEquipmentDraftSlot>> = useMemo(() => toEquipmentDraftTree(slots), [slots]);
  const selectedGroup: Nullable<string> = selectedSlot && toEquipmentDraftGroup(selectedSlot);

  const onSelect = useCallback(
    ({ payload }: ITreeNode<IEquipmentDraftSlot>) => {
      if (payload) {
        viewService.selectSlot(payload);
      }
    },
    [viewService]
  );

  const renderLabel = useCallback(
    (node: ITreeNode<IEquipmentDraftSlot>): ReactNode =>
      node.payload ? (
        <div className={"flex min-w-0 items-center gap-2"} title={describeEquipmentDraftSlot(node.payload)}>
          <EquipmentDraftSlotPictures
            className={"shrink-0"}
            slot={node.payload}
            pictureClassName={THUMBNAIL_CLASS_NAME}
          />

          <div className={"min-w-0 truncate"}>{node.label}</div>
        </div>
      ) : (
        <TreeRowLabel label={node.label} caption={formatCount(node.children?.length ?? 0)} captionTitle={"Slots"} />
      ),
    []
  );

  const toRow = useCallback(
    (slot: IEquipmentDraftSlot): IEditorSearchResultRow => ({
      description: describeEquipmentDraftSlot(slot),
      icon: <EquipmentDraftSlotPictures slot={slot} pictureClassName={THUMBNAIL_CLASS_NAME} />,
      id: slot.id,
      label: slot.section,
    }),
    []
  );

  // A slot picked on the sheet is shown in the list too, whichever group holds it.
  useEffect(() => {
    if (selectedGroup) {
      expand(selectedGroup);
    }
  }, [expand, selectedGroup]);

  return (
    <EditorSearchableNavList<IEquipmentDraftSlot>
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Slots"}
      searchLabel={"Filter slots"}
      resultsLabel={"Slot search results"}
      renderHeading={renderHeading}
      header={selectedSlot ? <EquipmentDraftSlotDetails slot={selectedSlot} /> : null}
      items={slots}
      toSearchText={toSearchText}
      toRow={toRow}
      onSelect={viewService.selectSlot}
    >
      <VirtualizedTree<IEquipmentDraftSlot>
        ariaLabel={"Slots"}
        rowHeight={ROW_HEIGHT}
        items={nodes}
        expandedIds={expandedIds}
        selectedId={selectedSlot?.id ?? null}
        renderLabel={renderLabel}
        onSelect={onSelect}
        onActivate={onSelect}
        onToggleExpanded={toggleExpanded}
      />
    </EditorSearchableNavList>
  );
}
