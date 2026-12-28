import { describe, expect, it } from "@jest/globals";

import {
  DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS,
  ILevelSunShaftsOptions,
  toLevelSunShaftsOptions,
} from "@/core/level/lib/weather/level-sun-shafts-options";

describe("toLevelSunShaftsOptions", () => {
  it("reads stored options back as they were set", () => {
    const options: ILevelSunShaftsOptions = { minimum: 0.3 };

    expect(toLevelSunShaftsOptions(JSON.parse(JSON.stringify(options)))).toEqual(options);
  });

  // An earlier version stored a step count too.
  it("holds the minimum to its bounds, defaults what does not read, and drops the rest", () => {
    expect(toLevelSunShaftsOptions({ minimum: 0.9, steps: 25 })).toEqual({ minimum: 0.5 });
    expect(toLevelSunShaftsOptions({ minimum: "ultra" })).toEqual(DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS);
    expect(toLevelSunShaftsOptions(null)).toEqual(DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS);
  });
});
