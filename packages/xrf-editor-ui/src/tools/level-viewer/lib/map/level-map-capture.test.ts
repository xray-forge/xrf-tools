import { describe, expect, it } from "@jest/globals";

import {
  ELevelMapArea,
  ILevelMapRect,
  ILevelMapVolume,
  toDefaultLevelMapParameters,
  toLevelMapAreaRect,
  toLevelMapRequest,
  toLevelMapVolume,
} from "@/tools/level-viewer/lib/map/level-map-capture";

const ZATON: ILevelMapRect = { minX: -600, minZ: -615, maxX: 600, maxZ: 585 };

const BOX: ILevelMapVolume = { rect: { minX: -700, minZ: -650, maxX: 700, maxZ: 640 }, bottom: -20, top: 80 };

describe("level map capture", () => {
  it("sends the area and the choices, leaving the size to the backend", () => {
    expect(toLevelMapRequest({ ...toDefaultLevelMapParameters(ZATON, BOX), longSide: 1024, isGrassed: true })).toEqual({
      area: ZATON,
      bottom: -20,
      top: 80,
      longSide: 1024,
      supersampling: null,
      settleFrames: 16,
      isGrassed: true,
    });
  });

  it("takes the area from where it comes, a custom one keeping what it has", () => {
    const custom: ILevelMapRect = { minX: 0, minZ: 0, maxX: 10, maxZ: 10 };

    expect(toLevelMapAreaRect(ELevelMapArea.LEVEL_MAP, ZATON, BOX, custom)).toBe(ZATON);
    expect(toLevelMapAreaRect(ELevelMapArea.LEVEL_MAP, null, BOX, custom)).toBe(BOX.rect);
    expect(toLevelMapAreaRect(ELevelMapArea.LEVEL_GEOMETRY, ZATON, BOX, custom)).toBe(BOX.rect);
    expect(toLevelMapAreaRect(ELevelMapArea.CUSTOM, ZATON, BOX, custom)).toBe(custom);
  });

  it("opens on the level's map, or its box where it lays none", () => {
    expect(toDefaultLevelMapParameters(ZATON, BOX)).toMatchObject({ area: ELevelMapArea.LEVEL_MAP, rect: ZATON });
    expect(toDefaultLevelMapParameters(null, BOX)).toMatchObject({
      area: ELevelMapArea.LEVEL_GEOMETRY,
      rect: BOX.rect,
      bottom: -20,
      top: 80,
    });
  });

  it("reads a level's box in engine space, z the other way", () => {
    expect(
      toLevelMapVolume({
        boundingBox: { min: { x: -1, y: -2, z: -3 }, max: { x: 4, y: 5, z: 6 } },
        boundingSphere: { center: { x: 0, y: 0, z: 0 }, radius: 1 },
      })
    ).toEqual({ rect: { minX: -1, minZ: -6, maxX: 4, maxZ: 3 }, bottom: -2, top: 5 });
  });
});
