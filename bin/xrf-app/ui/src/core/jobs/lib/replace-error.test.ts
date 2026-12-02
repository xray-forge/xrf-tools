import { describe, expect, it } from "@jest/globals";

import { isReplaceError } from "./replace-error";

describe("isReplaceError", () => {
  it("tells a refusal over files already there from any other failure", () => {
    expect(
      isReplaceError(new Error("C:\\out already holds what this run writes (all.spawn); force it to replace them"))
    ).toBe(true);
    expect(isReplaceError(new Error("The spawn file is not one"))).toBe(false);
    expect(isReplaceError(null)).toBe(false);
  });
});
