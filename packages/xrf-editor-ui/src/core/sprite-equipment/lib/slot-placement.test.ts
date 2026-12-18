import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSheetSize, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { findFreeSlotPlace, findSheetSizeRefusal, findSlotRefusal } from "./slot-placement";

interface ISlotPlacementCase {
  name: string;
  /** Where earlier drops laid items, by section. */
  placed: Record<string, Rect<number>>;
  slot: Array<string>;
  to: Rect<number>;
  refusal: Nullable<{ offSheet?: true; over?: string }>;
}

interface ISlotPlacements {
  columns: number;
  rows: number;
  sprites: Array<Pick<EquipmentSprite, "section" | "cells">>;
  cases: Array<ISlotPlacementCase>;
}

/** The cases the save's own check is held to as well, in the crate that saves. */
const PLACEMENTS: ISlotPlacements = JSON.parse(
  readFileSync(
    resolve(
      __dirname,
      "../../../../../../bin/xrf-editor/crates/xrf-editor-sprite-equipment/src/fixtures/slot-placements.json"
    ),
    "utf8"
  )
);

describe("findSlotRefusal", () => {
  it.each(PLACEMENTS.cases.map((it: ISlotPlacementCase) => [it.name, it] as const))(
    "is held to the save's case: %s",
    (_, { placed, refusal, slot, to }: ISlotPlacementCase) => {
      const sprites: Array<EquipmentSprite> = PLACEMENTS.sprites.map(({ section, cells }) => {
        const place: Maybe<Rect<number>> = placed[section];

        return { cells: place ?? cells, claim: "declared", customIcon: null, origin: null, section } as EquipmentSprite;
      });

      const read: ReadonlyMap<string, Rect<number>> = new Map(
        PLACEMENTS.sprites.map(({ section, cells }) => [section, cells] as const)
      );

      expect(findSlotRefusal(sprites, read, slot, to, PLACEMENTS.columns, PLACEMENTS.rows)).toBe(
        refusal?.offSheet ? "It would lie off the sheet" : refusal?.over ? `It would lie over ${refusal.over}` : null
      );
    }
  );
});

describe("findFreeSlotPlace", () => {
  const sprites: Array<EquipmentSprite> = PLACEMENTS.sprites.map(
    ({ section, cells }) => ({ cells, claim: "declared", customIcon: null, origin: null, section }) as EquipmentSprite
  );
  const shared: Rect<number> = { height: 1, width: 2, x: 0, y: 0 };

  it("finds the nearest cells an item leaving a shared slot can lie in alone", () => {
    expect(findFreeSlotPlace(sprites, ["ak"], shared, PLACEMENTS.columns, PLACEMENTS.rows)).toEqual({
      ...shared,
      y: 1,
    });
  });

  it("finds none where every cells it fits lie over another slot", () => {
    expect(findFreeSlotPlace(sprites, ["ak"], shared, 2, 1)).toBeNull();
  });
});

describe("findSheetSizeRefusal", () => {
  function sprite(section: string, x: number): EquipmentSprite {
    return { cells: { height: 1, width: 1, x, y: 0 }, section } as EquipmentSprite;
  }

  function size(columns: number): EquipmentSheetSize {
    return { columns, rows: 1 };
  }

  const sprites: Array<EquipmentSprite> = [sprite("bread", 1), sprite("lost", 5)];

  it("refuses losing the cells an item on the sheet lies in, or every cell", () => {
    expect(findSheetSizeRefusal(sprites, size(3), size(2))).toBeNull();
    expect(findSheetSizeRefusal(sprites, size(3), size(1))).toBe("bread lies in the cells it would lose");
    expect(findSheetSizeRefusal(sprites, size(3), size(0))).toBe("A sheet has a cell at least");
  });

  it("lets a sheet grow towards an item lying off it", () => {
    expect(findSheetSizeRefusal(sprites, size(3), size(4))).toBeNull();
  });
});
