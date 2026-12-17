import { describe, expect, it } from "@jest/globals";

import { formatCentimetres } from "#/length";

describe("formatCentimetres", () => {
  it("writes metres as whole centimetres, or with the decimals asked for", () => {
    expect(formatCentimetres(0.06)).toBe("6 cm");
    expect(formatCentimetres(0.0175, 1)).toBe("1.8 cm");
  });
});
