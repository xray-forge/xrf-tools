import { useInjection } from "@wirestate/react";
import { EMPTY_ARRAY } from "@xrf/collections";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { IPanZoomPoint, IPanZoomRect, IPanZoomSize, PAN_ZOOM_FIT } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { CircularProgress } from "@xrf/ui/feedback";
import { IImageViewportView, ImageViewport, PanZoomController } from "@xrf/ui/media/image-viewport";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import {
  describeEquipmentSheet,
  IEquipmentLayout,
  IEquipmentSheetPicture,
  isSameRect,
  toCellAt,
  toSheetRect,
} from "@/core/sprite-equipment/lib";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentGridService, IEquipmentSlotDrag } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentGridCanvas } from "./EquipmentGridCanvas";
import { EquipmentGridMoveOver } from "./EquipmentGridMoveOver";
import { EquipmentLayersCanvas } from "./EquipmentLayersCanvas";
import { IEquipmentGridHover, useEquipmentGridHover } from "./use-equipment-grid-hover";
import { useIsAltHeld } from "./use-is-alt-held";

/**
 * The open sheet, with the lattice drawn over it, as large as its grid is sized: cells it gains are shown empty, and
 * those it loses cut off. A slot is dragged elsewhere by its picture: it is drawn where it would go, outlined in the
 * error's colour where it cannot, and where it was is shown empty. With Alt held, the item picked leaves a shared slot
 * alone with a copy of its picture, which the pointer tells as a copy over such a slot.
 */
export function EquipmentSpriteViewer({
  "data-testid": dataTestId = "equipment-sprite-viewer",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const spriteEquipmentService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);
  const viewService: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  // Held here rather than by the viewport, which would fit the picture again as the new sheet takes the open one's place.
  const [controller] = useState<PanZoomController>(() => new PanZoomController());

  const sprite: Nullable<IOpenEquipmentSprite> = spriteEquipmentService.spriteImage.value;
  const cellSize: number = spriteEquipmentService.cellSize;
  const isLoading: boolean = spriteEquipmentService.spriteImage.isLoading;
  const isGridVisible: boolean = spriteEquipmentService.isGridVisible;
  const isOccupancyVisible: boolean = spriteEquipmentService.isOccupancyVisible;

  const picture: Nullable<IEquipmentSheetPicture> = viewService.shown;
  const slots: Nullable<ReadonlyArray<IEquipmentDraftSlot>> = viewService.isDraftShown ? viewService.slots : null;
  const openingId: Nullable<string> = sprite?.sessionId ?? null;

  const layout: Nullable<IEquipmentLayout> = gridService.layout;
  const sheet: Nullable<IPanZoomSize> = gridService.sheetPixels;
  const scale: number = picture ? cellSize / picture.cellSize : 1;
  // Laid out in the open sheet's pixels, so a slot stays in its place whichever sheet is shown.
  const shownWidth: number = picture ? picture.image.width * scale : 0;
  const shownHeight: number = picture ? picture.image.height * scale : 0;
  const hover: IEquipmentGridHover = useEquipmentGridHover(layout);
  const drag: Nullable<IEquipmentSlotDrag> = gridService.drag;
  const isAltHeld: boolean = useIsAltHeld();
  const hovered: ReadonlyArray<EquipmentSprite> =
    gridService.canMove && layout && hover.hoveredCell ? layout.at(hover.hoveredCell) : EMPTY_ARRAY;
  const isOverSharedSlot: boolean = hovered.some((it: EquipmentSprite) =>
    hovered.some((other: EquipmentSprite) => other !== it && isSameRect(other.cells, it.cells))
  );
  const cursor: Maybe<string> = drag
    ? drag.refusal
      ? "not-allowed"
      : "grabbing"
    : isAltHeld && isOverSharedSlot
      ? "copy"
      : hovered.length > 0
        ? "grab"
        : undefined;

  const holes: Maybe<ReadonlyArray<IPanZoomRect>> = useMemo(() => {
    if (!picture || !sheet) {
      return undefined;
    }

    // What the grid gains past the picture shown, as the sheet will hold nothing there.
    const gained: Array<IPanZoomRect> = [
      { height: sheet.height, width: sheet.width - shownWidth, x: shownWidth, y: 0 },
      { height: sheet.height - shownHeight, width: Math.min(shownWidth, sheet.width), x: 0, y: shownHeight },
    ].filter((rect: IPanZoomRect) => rect.width > 0 && rect.height > 0);

    return [...picture.holes.map((cells: Rect<number>) => toSheetRect(cellSize, cells)), ...gained];
  }, [cellSize, picture, sheet, shownHeight, shownWidth]);

  const onClick = useCallback(
    (point: IPanZoomPoint): void => gridService.selectCell(layout ? toCellAt(layout.grid, point.x, point.y) : null),
    [gridService, layout]
  );

  const renderOverlay = useCallback(
    (view: IImageViewportView): Nullable<ReactElement> =>
      layout ? (
        <>
          {picture?.layers.length ? <EquipmentLayersCanvas view={view} picture={picture} cellSize={cellSize} /> : null}

          <EquipmentGridCanvas
            view={view}
            layout={layout}
            slots={slots}
            isGridVisible={isGridVisible}
            isOccupancyVisible={isOccupancyVisible}
            hoveredCell={hover.hoveredCell}
            selectedCell={gridService.selectedCell}
            selectedSlot={viewService.selectedSlot}
            draggedCells={drag?.to ?? null}
            isDragRefused={Boolean(drag?.refusal)}
          />
        </>
      ) : null,
    [
      cellSize,
      drag,
      gridService.selectedCell,
      viewService.selectedSlot,
      hover.hoveredCell,
      isGridVisible,
      isOccupancyVisible,
      layout,
      picture,
      slots,
    ]
  );

  useEffect(() => controller.set(PAN_ZOOM_FIT), [controller, openingId]);

  if (!sprite || !picture || !layout || !sheet) {
    return (
      <div data-testid={dataTestId} id={id} className={cn("flex h-full w-full items-center justify-center", className)}>
        {isLoading ? (
          <CircularProgress size={28} />
        ) : (
          <Typography variant={"body2"} color={"text.secondary"}>
            No sprite open
          </Typography>
        )}
      </div>
    );
  }

  return (
    <div data-testid={dataTestId} id={id} className={cn("relative flex h-full min-h-0 w-full min-w-0", className)}>
      <ImageViewport
        src={picture.image.src}
        alt={describeEquipmentSheet(sprite.metadata.open.sheet)}
        controller={controller}
        width={sheet.width}
        height={sheet.height}
        imageWidth={shownWidth}
        imageHeight={shownHeight}
        holes={holes}
        cursor={cursor}
        renderOverlay={renderOverlay}
        onContentPointerMove={hover.onPointerMove}
        onContentClick={onClick}
        onContentPress={gridService.press}
      />

      {hover.hoveredCell ? <EquipmentGridMoveOver cell={hover.hoveredCell} /> : null}
    </div>
  );
}
