import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { findSlotRefusal } from "./slot-placement";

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

      expect(findSlotRefusal(sprites, slot, to, PLACEMENTS.columns, PLACEMENTS.rows)).toBe(
        refusal?.offSheet ? "It would lie off the sheet" : refusal?.over ? `It would lie over ${refusal.over}` : null
      );
    }
  );
});
