import { describe, expect, it } from "@jest/globals";

import { assertExhaustive } from "#/exhaustive";

describe("assertExhaustive", () => {
  it("names what arrived where nothing should have", () => {
    // Only a value outside the declared type reaches the call.
    expect(() => assertExhaustive("shaders" as never)).toThrow('Unhandled case: "shaders"');
  });
});
