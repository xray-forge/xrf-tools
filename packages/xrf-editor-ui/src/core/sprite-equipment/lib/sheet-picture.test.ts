import { describe, expect, it } from "@jest/globals";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentSprite, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { IEquipmentSheetPicture, toPlacedPicture, toSeenLayers } from "./sheet-picture";

/** A sheet shown by its image alone, and one whose slot at the corner is a layer of its own. */
const SHEET: HTMLImageElement = new Image(400, 100);
const ENTRY: HTMLImageElement = new Image(100, 100);

function mockPicture(isLayered: boolean): IEquipmentSheetPicture {
  return {
    cellSize: 100,
    holes: [],
    image: SHEET,
    layers: isLayered ? [{ cells: mockRect(), crop: null, image: ENTRY }] : [],
  };
}

describe("toPlacedPicture", () => {
  const corner: Rect<number> = mockRect();
  const far: Rect<number> = mockRect({ x: 3 });
  const laid: Array<EquipmentSprite> = [mockEquipmentSprite("ak"), mockEquipmentSprite("ak_up")];

  function place(...cells: Array<Rect<number>>): Array<EquipmentSprite> {
    return laid.map((sprite: EquipmentSprite, index: number) => ({ ...sprite, cells: cells[index] }));
  }

  it("empties where a slot was and where it goes, and cuts it from the image to draw it there", () => {
    const moved: IEquipmentSheetPicture = toPlacedPicture(mockPicture(false), laid, place(far, far));

    expect(moved.holes).toEqual([corner, far]);
    expect(moved.layers).toEqual([{ cells: far, crop: corner, image: SHEET }]);
    expect(toSeenLayers(moved, corner)).toEqual({ isImageSeen: false, layers: [] });
  });

  it("takes a slot's own layer along, and draws again a slot left in place that lay over where it was", () => {
    const over: Rect<number> = mockRect({ width: 2 });
    const sprites: Array<EquipmentSprite> = [...laid, mockEquipmentSprite("wide", { cells: over })];
    const moved: IEquipmentSheetPicture = toPlacedPicture(mockPicture(true), sprites, [...place(far, far), sprites[2]]);

    expect(moved.layers).toEqual([
      { cells: over, crop: over, image: SHEET },
      { cells: far, crop: null, image: ENTRY },
    ]);
  });

  it("gives an item leaving a slot a copy of its picture, and leaves the slot as it is", () => {
    const moved: IEquipmentSheetPicture = toPlacedPicture(mockPicture(true), laid, place(corner, far));

    expect(moved.holes).toEqual([far]);
    expect(moved.layers).toEqual([
      { cells: corner, crop: null, image: ENTRY },
      { cells: far, crop: null, image: ENTRY },
    ]);
  });

  it("leaves a picture with nothing moved as it is", () => {
    const picture: IEquipmentSheetPicture = mockPicture(true);

    expect(toPlacedPicture(picture, laid, laid)).toBe(picture);
  });
});
