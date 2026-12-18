import { useInjection } from "@wirestate/react";
import { EquipmentSheetSize } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPopoverAction } from "@xrf/ui/editor/popover-action";
import { EditorPopoverContent } from "@xrf/ui/editor/popover-content";
import {
  EditorPopoverNote,
  EditorPopoverRow,
  EditorPopoverSwitchRow,
  IEditorPopoverRowControlProps,
} from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AddCircleIcon as AddIcon } from "@xrf/ui/icons/add-circle";
import { GridOnIcon as GridIcon } from "@xrf/ui/icons/grid-on";
import { RemoveCircleIcon as RemoveIcon } from "@xrf/ui/icons/remove-circle";
import { ReactElement, useCallback } from "react";

import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** How much one step moves the cell size, in sheet pixels. */
const GRID_SIZE_STEP: number = 5;

/** One side of the sheet's grid a person grows or shrinks. */
interface IEquipmentSheetSide {
  key: keyof EquipmentSheetSize;
  label: string;
  /** One of its cells' lines, as the actions name it. */
  line: string;
}

const SHEET_SIDES: ReadonlyArray<IEquipmentSheetSide> = [
  { key: "columns", label: "Columns", line: "column" },
  { key: "rows", label: "Rows", line: "row" },
];

/** Why the sheet's grid cannot be sized at all. */
const SHEET_FIXED: string = "Sized only where the items can be written and the lattice is the sheet's own cells";

/**
 * The lattice drawn over the sheet: whether it is shown, how big its cells are, and how many cells the sheet has. The
 * sheet grows and shrinks from its top left, one step a change, where its items can be written; it never loses cells
 * an item lies in.
 */
export function EquipmentGridOptions({
  "data-testid": dataTestId = "equipment-grid-options",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const spriteEquipmentService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);

  const isGridVisible: boolean = spriteEquipmentService.isGridVisible;
  const gridSize: number = spriteEquipmentService.gridSize;
  const cellSize: number = spriteEquipmentService.cellSize;
  const isSheetSize: boolean = gridSize === cellSize;
  const sheetCells: Nullable<EquipmentSheetSize> = gridService.sheetCells
    ? { columns: gridService.sheetCells.width, rows: gridService.sheetCells.height }
    : null;

  const onToggle = useCallback(
    () => spriteEquipmentService.setGridVisibility(!isGridVisible),
    [isGridVisible, spriteEquipmentService]
  );

  const onDecrease = useCallback(
    () => spriteEquipmentService.setGridSize(gridSize - GRID_SIZE_STEP),
    [gridSize, spriteEquipmentService]
  );

  const onIncrease = useCallback(
    () => spriteEquipmentService.setGridSize(gridSize + GRID_SIZE_STEP),
    [gridSize, spriteEquipmentService]
  );

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Grid"}
      description={isGridVisible ? `Grid: ${gridSize}px cells` : "Grid: hidden"}
      icon={<GridIcon />}
      // A size the sheet is not laid out by is worth noticing from the toolbar, without opening anything.
      isActive={!isSheetSize}
    >
      <EditorPopoverContent
        label={"Grid"}
        resetLabel={`Reset to the sheet's ${cellSize}px`}
        onReset={isSheetSize ? undefined : spriteEquipmentService.resetGridSize}
      >
        <EditorPopoverSwitchRow label={"Show cells"} isChecked={isGridVisible} onChange={onToggle} />

        <EditorPopoverRow label={"Cell size"}>
          {(control: IEditorPopoverRowControlProps) => (
            <div {...control} role={"group"} className={"flex items-center gap-1"}>
              <EditorIconAction
                label={"Decrease grid size"}
                description={`Decrease the grid cell size by ${GRID_SIZE_STEP} pixels`}
                icon={<RemoveIcon />}
                onClick={onDecrease}
              />

              <span className={"min-w-10 text-center text-xs"}>{`${gridSize}px`}</span>

              <EditorIconAction
                label={"Increase grid size"}
                description={`Increase the grid cell size by ${GRID_SIZE_STEP} pixels`}
                icon={<AddIcon />}
                onClick={onIncrease}
              />
            </div>
          )}
        </EditorPopoverRow>

        {sheetCells
          ? SHEET_SIDES.map((side: IEquipmentSheetSide) => (
              <EquipmentSheetSideRow key={side.key} side={side} size={sheetCells} gridService={gridService} />
            ))
          : null}

        <EditorPopoverNote>
          {isSheetSize
            ? `The sheet has ${cellSize}px a cell, so a cell here is one inv_grid unit.`
            : `The sheet has ${cellSize}px a cell. At this size the lattice is a guide, and the readout no longer matches inv_grid_x.`}
        </EditorPopoverNote>
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}

interface IEquipmentSheetSideRowProps {
  side: IEquipmentSheetSide;
  size: EquipmentSheetSize;
  gridService: EquipmentGridService;
}

/** Grows or shrinks one side of the sheet's grid by a cell, saying why it cannot where it cannot. */
function EquipmentSheetSideRow({ side, size, gridService }: IEquipmentSheetSideRowProps): ReactElement {
  const { key } = side;
  const fixed: Nullable<string> = gridService.canMove ? null : SHEET_FIXED;
  const refusal: Nullable<string> = fixed ?? gridService.findResizeRefusal({ ...size, [key]: size[key] - 1 });

  const onShrink = useCallback(() => gridService.resize({ ...size, [key]: size[key] - 1 }), [gridService, key, size]);

  const onGrow = useCallback(() => gridService.resize({ ...size, [key]: size[key] + 1 }), [gridService, key, size]);

  return (
    <EditorPopoverRow label={side.label}>
      {(control: IEditorPopoverRowControlProps) => (
        <div {...control} role={"group"} className={"flex items-center gap-1"}>
          <EditorIconAction
            label={`Remove a sheet ${side.line}`}
            description={refusal ?? `Remove the sheet's last ${side.line}`}
            icon={<RemoveIcon />}
            isDisabled={refusal !== null}
            onClick={onShrink}
          />

          <span className={"min-w-10 text-center text-xs"}>{size[side.key]}</span>

          <EditorIconAction
            label={`Add a sheet ${side.line}`}
            description={fixed ?? `Add an empty ${side.line} to the sheet`}
            icon={<AddIcon />}
            isDisabled={fixed !== null}
            onClick={onGrow}
          />
        </div>
      )}
    </EditorPopoverRow>
  );
}
