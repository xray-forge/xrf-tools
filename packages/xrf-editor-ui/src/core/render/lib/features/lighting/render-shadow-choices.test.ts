import { describe, expect, it } from "@jest/globals";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import {
  formatShadowBias,
  RENDER_SHADOW_SWAY_RATE_OPTIONS,
  toShadowSwayRates,
} from "@/core/render/lib/features/lighting/render-shadow-choices";

describe("formatShadowBias", () => {
  it("reads the bias to the quarter step it is set in", () => {
    expect(formatShadowBias(0.25)).toBe("0.25");
  });
});

describe("toShadowSwayRates", () => {
  it("sways the nearest two cascades at the rate chosen and the far two at half of it", () => {
    expect(toShadowSwayRates(30)).toEqual([30, 30, 15, 15]);
    expect(toShadowSwayRates(60)).toEqual([60, 60, 30, 30]);
  });

  it("offers each near rate under the far rate it gives", () => {
    expect(RENDER_SHADOW_SWAY_RATE_OPTIONS.map((option: IChoiceFormRowOption<string>) => option.label)).toEqual([
      "30 Hz near, 15 far",
      "60 Hz near, 30 far",
    ]);
  });
});
