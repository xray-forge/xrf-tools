import { describe, expect, it } from "@jest/globals";
import { ERenderFoliageMode } from "@xrf/ipc/types/xrf-renderer-contract";

import {
  LEVEL_FOLIAGE_LIGHT_KEYS,
  LEVEL_FOLIAGE_MOTION_KEYS,
  LEVEL_FOLIAGE_SHADOW_KEYS,
  resetLevelFoliageKeys,
} from "@/core/level/lib/features/level-foliage-keys";
import { DEFAULT_RENDER_GRASS_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { TRenderFoliageSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

const SETTINGS: TRenderFoliageSettings = DEFAULT_RENDER_GRASS_SETTINGS.foliage;

describe("resetLevelFoliageKeys", () => {
  it("splits the foliage between the two popovers, every key one popover's", () => {
    expect([...LEVEL_FOLIAGE_MOTION_KEYS, ...LEVEL_FOLIAGE_LIGHT_KEYS, ...LEVEL_FOLIAGE_SHADOW_KEYS].sort()).toEqual(
      Object.keys(SETTINGS).sort()
    );
  });

  it("sets the motion back, keeping the light through leaves the view set", () => {
    const foliage: Partial<TRenderFoliageSettings> = {
      mode: ERenderFoliageMode.FLOW_FIELD,
      sssIntensity: 0.25,
      treesBend: 0.5,
    };

    expect(resetLevelFoliageKeys({ density: 2, foliage }, LEVEL_FOLIAGE_MOTION_KEYS)).toEqual({
      density: 2,
      foliage: { sssIntensity: 0.25 },
    });
  });

  it("leaves the foliage to the settings once the view holds none of it", () => {
    expect(resetLevelFoliageKeys({ density: 2, foliage: { treesBend: 2 } }, LEVEL_FOLIAGE_MOTION_KEYS)).toEqual({
      density: 2,
    });
    expect(resetLevelFoliageKeys({ radius: 30 }, LEVEL_FOLIAGE_LIGHT_KEYS)).toEqual({ radius: 30 });
  });
});
