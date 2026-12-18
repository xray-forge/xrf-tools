import { describe, expect, it } from "@jest/globals";
import { Rect } from "@xrf/ipc/types/xrf-math";

import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { IEquipmentSheetPicture, toMovedPicture, toSeenLayers } from "./sheet-picture";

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

describe("toMovedPicture", () => {
  const corner: Rect<number> = mockRect();
  const far: Rect<number> = mockRect({ x: 3 });

  it("empties where a slot was and where it goes, and cuts it from the image to draw it there", () => {
    const moved: IEquipmentSheetPicture = toMovedPicture(mockPicture(false), [{ from: corner, to: far }], []);

    expect(moved.holes).toEqual([corner, far]);
    expect(moved.layers).toEqual([{ cells: far, crop: corner, image: SHEET }]);
    expect(toSeenLayers(moved, corner)).toEqual({ isImageSeen: false, layers: [] });
  });

  it("takes a slot's own layer along, and draws again a slot left in place that lay over where it was", () => {
    const over: Rect<number> = mockRect({ width: 2 });
    const moved: IEquipmentSheetPicture = toMovedPicture(mockPicture(true), [{ from: corner, to: far }], [over, over]);

    expect(moved.layers).toEqual([
      { cells: over, crop: over, image: SHEET },
      { cells: far, crop: null, image: ENTRY },
    ]);
  });

  it("leaves a picture with nothing moved as it is", () => {
    const picture: IEquipmentSheetPicture = mockPicture(true);

    expect(toMovedPicture(picture, [], [corner])).toBe(picture);
  });
});
