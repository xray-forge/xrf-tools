import { describe, expect, it, jest } from "@jest/globals";
import { EEquipmentSlotClaim } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentDraftEntry, mockEquipmentSprite, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { toEquipmentLayout } from "@/core/sprite-equipment/lib";
import { toEquipmentDraftSlots } from "@/tools/sprite-equipment-editor/lib/draft";

import { IEquipmentGridPalette } from "./equipment-grid-palette";
import { IEquipmentGridFrame, paintEquipmentGrid } from "./EquipmentGridPainter";

/** Named rather than themed, so an assertion says which mark it is looking at. */
const PALETTE: IEquipmentGridPalette = {
  hover: "hover",
  line: "line",
  declared: "declared",
  disputed: "disputed",
  failed: "failed",
  kept: "kept",
  probable: "probable",
  sharedEdge: "shared-edge",
  outside: "outside",
  outsideEdge: "outside-edge",
  selected: "selected",
  selectedEdge: "selected-edge",
  refusedEdge: "refused-edge",
};

/**
 * A context that records what it was asked to do, since jsdom draws nothing.
 *
 * @param fills - Collects the fill in force at each `fillRect`, which a plain recorder cannot answer because
 *   `fillStyle` is assigned immediately before every call and only the last one survives.
 * @returns The recorder.
 */
function mockContext(fills: Array<string> = []): CanvasRenderingContext2D {
  const context = {
    beginPath: jest.fn(),
    fillRect: jest.fn(() => fills.push(String(context.fillStyle))),
    lineTo: jest.fn(),
    moveTo: jest.fn(),
    stroke: jest.fn(),
    strokeRect: jest.fn(),
  } as unknown as CanvasRenderingContext2D;

  return context;
}

/**
 * One frame over a twenty by ten cell sheet, drawn at one to one with no camera offset.
 *
 * @param overrides - What this case varies.
 * @returns The frame to paint.
 */
function mockFrame(overrides: Partial<IEquipmentGridFrame> = {}): IEquipmentGridFrame {
  return {
    draggedCells: null,
    hoveredCell: null,
    isDragRefused: false,
    isGridVisible: true,
    isOccupancyVisible: true,
    layout: toEquipmentLayout(1000, 500, 50, []),
    palette: PALETTE,
    selectedCell: null,
    selectedSlot: null,
    slots: null,
    transform: { offsetX: 0, offsetY: 0, scale: 1 },
    viewport: { width: 1000, height: 500 },
    ...overrides,
  };
}

describe("paintEquipmentGrid", () => {
  it("shades a declared slot apart from an inferred one, so neither reads as the other", () => {
    const fills: Array<string> = [];
    const context: CanvasRenderingContext2D = mockContext(fills);

    paintEquipmentGrid(
      context,
      mockFrame({
        layout: toEquipmentLayout(1000, 500, 50, [
          mockEquipmentSprite("wpn_ak74", { cells: mockRect({ x: 2, y: 1, width: 3, height: 2 }) }),
          mockEquipmentSprite("wpn_pm", { cells: mockRect({ x: 6, y: 0 }), claim: EEquipmentSlotClaim.DECLARED }),
        ]),
      })
    );

    expect(context.fillRect).toHaveBeenCalledWith(100, 50, 150, 100);
    expect(context.fillRect).toHaveBeenCalledWith(300, 0, 50, 50);
    expect(fills).toEqual(["probable", "declared"]);
  });

  it("shades a slot many sections share once, as declared where one declares it, and outlines it", () => {
    // Stacked, a slot a dozen items share would turn solid and hide the icon under it.
    const fills: Array<string> = [];
    const context: CanvasRenderingContext2D = mockContext(fills);
    const shared = mockRect({ x: 2, y: 1, width: 2, height: 1 });

    paintEquipmentGrid(
      context,
      mockFrame({
        layout: toEquipmentLayout(1000, 500, 50, [
          mockEquipmentSprite("ammo_9x18_fmj", { cells: shared }),
          mockEquipmentSprite("ammo_9x18_pmm", { cells: shared, claim: EEquipmentSlotClaim.DECLARED }),
          mockEquipmentSprite("ammo_9x18_ap", { cells: shared }),
          mockEquipmentSprite("wpn_pm", { cells: mockRect({ x: 6, y: 0 }) }),
        ]),
      })
    );

    expect(fills).toEqual(["declared", "probable"]);
    expect(context.strokeRect).toHaveBeenCalledTimes(1);
    expect(context.strokeRect).toHaveBeenCalledWith(100.5, 50.5, 99, 49);
  });

  it("shades the slots of a new sheet that are worth a look, in place of the claims", () => {
    const fills: Array<string> = [];

    paintEquipmentGrid(
      mockContext(fills),
      mockFrame({
        layout: toEquipmentLayout(1000, 500, 50, [mockEquipmentSprite("wpn_ak74")]),
        slots: toEquipmentDraftSlots([
          mockEquipmentDraftEntry("wpn_ak74"),
          mockEquipmentDraftEntry("wpn_pm", {
            content: { isBlank: false, kind: "kept", reason: { kind: "disputed" } },
          }),
        ]),
      })
    );

    expect(fills).toEqual(["disputed"]);
  });

  it("outlines a claim that leaves the picture, and shades the region it reaches into", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentGrid(
      context,
      mockFrame({
        layout: toEquipmentLayout(1000, 500, 50, [
          mockEquipmentSprite("over_the_edge", { cells: mockRect({ x: 21 }) }),
        ]),
      })
    );

    // The strip past the right edge of a twenty column sheet, and the rectangle sitting out in it.
    expect(context.fillRect).toHaveBeenCalledWith(1000, 0, 100, 500);
    expect(context.strokeRect).toHaveBeenCalledWith(1050.5, 0.5, 49, 49);
  });

  it("draws no lattice when the grid is hidden", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentGrid(context, mockFrame({ isGridVisible: false }));

    expect(context.stroke).not.toHaveBeenCalled();
  });

  it("draws no lattice once a cell is narrower than the lines around it", () => {
    const context: CanvasRenderingContext2D = mockContext();

    // Fifty pixel cells at a twelfth of their size are four pixels across, which is the floor.
    paintEquipmentGrid(context, mockFrame({ transform: { offsetX: 0, offsetY: 0, scale: 0.05 } }));

    expect(context.stroke).not.toHaveBeenCalled();
  });

  it("draws only the lattice lines the viewport can see", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentGrid(
      context,
      mockFrame({
        layout: toEquipmentLayout(100000, 100000, 50, []),
        viewport: { width: 200, height: 100 },
      })
    );

    // Five columns and three rows of boundary fit a 200x100 pane, not the two thousand the sheet holds.
    expect((context.moveTo as jest.Mock).mock.calls).toHaveLength(5 + 3);
  });

  it("marks the hovered and selected cells", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentGrid(context, mockFrame({ hoveredCell: [1, 2], selectedCell: [3, 4] }));

    expect(context.fillRect).toHaveBeenCalledWith(100, 50, 50, 50);
    expect(context.fillRect).toHaveBeenCalledWith(200, 150, 50, 50);
    // The open cell is outlined as well as shaded, so it stays distinct from the one merely under the pointer.
    expect(context.strokeRect).toHaveBeenCalledWith(200.5, 150.5, 49, 49);
  });

  it("shades nothing while the occupancy is hidden, so the icons can be looked at", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentGrid(
      context,
      mockFrame({
        isOccupancyVisible: false,
        layout: toEquipmentLayout(1000, 500, 50, [
          mockEquipmentSprite("wpn_ak74", { cells: mockRect({ x: 2, y: 1, width: 3, height: 2 }) }),
        ]),
      })
    );

    expect(context.fillRect).not.toHaveBeenCalled();
  });

  it("marks the region past the picture even while the occupancy is hidden", () => {
    const context: CanvasRenderingContext2D = mockContext();

    // Absence of picture rather than an annotation over it, so hiding the shading does not hide this.
    paintEquipmentGrid(
      context,
      mockFrame({
        isOccupancyVisible: false,
        layout: toEquipmentLayout(1000, 500, 50, [
          mockEquipmentSprite("over_the_edge", { cells: mockRect({ x: 21 }) }),
        ]),
      })
    );

    expect(context.fillRect).toHaveBeenCalledWith(1000, 0, 100, 500);
  });

  it("outlines where a dragged slot would go, in the error's colour where it cannot", () => {
    function outline(isDragRefused: boolean): unknown {
      const context: CanvasRenderingContext2D = mockContext();
      const styles: Array<string> = [];

      jest.mocked(context.strokeRect).mockImplementation(() => styles.push(String(context.strokeStyle)));
      paintEquipmentGrid(
        context,
        mockFrame({ draggedCells: mockRect({ width: 2, x: 3, y: 1 }), isDragRefused, isGridVisible: false })
      );

      return [jest.mocked(context.strokeRect).mock.calls.at(-1), styles.at(-1)];
    }

    expect(outline(false)).toEqual([[150.5, 50.5, 99, 49], "selected-edge"]);
    expect(outline(true)).toEqual([[150.5, 50.5, 99, 49], "refused-edge"]);
  });
});
