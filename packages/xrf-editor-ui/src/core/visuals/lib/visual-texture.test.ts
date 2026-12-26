import { describe, expect, it } from "@jest/globals";

import { mockTextureDependency } from "@/core/visuals/fixtures/visual.mocks";
import { EVisualTextureState, toInitialTextureState } from "@/core/visuals/lib/visual-texture";

describe("toInitialTextureState", () => {
  it("separates a texture that was not found from a reference that was never usable", () => {
    // Both are untextured, but only a rejected reference is the model's fault.
    expect(toInitialTextureState({ kind: "noScope" })).toBe(EVisualTextureState.UNRESOLVED);
    expect(toInitialTextureState({ kind: "missing", roots: ["C:\\gamedata"] })).toBe(EVisualTextureState.UNRESOLVED);
    expect(toInitialTextureState({ kind: "rejected", reason: "not a logical path" })).toBe(EVisualTextureState.FAILED);
    expect(toInitialTextureState(mockTextureDependency().resolution)).toBe(EVisualTextureState.LOADING);
  });
});
