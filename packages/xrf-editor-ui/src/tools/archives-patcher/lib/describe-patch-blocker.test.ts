import { describe, expect, it } from "@jest/globals";

import { describePatchBlocker, IPatchReadiness } from "@/tools/archives-patcher/lib/describe-patch-blocker";

const READY: IPatchReadiness = {
  destination: "out",
  input: "game",
  isBusy: false,
  isDeliveringOwnTree: false,
  name: "patch",
  target: null,
  volumeSizeError: null,
};

describe("describePatchBlocker", () => {
  it("names the reason that applies", () => {
    expect(describePatchBlocker(READY)).toBeNull();
    expect(describePatchBlocker({ ...READY, isBusy: true })).toMatch(/running/);
    expect(describePatchBlocker({ ...READY, input: null })).toMatch(/game and an output/);
    expect(describePatchBlocker({ ...READY, isDeliveringOwnTree: true })).toMatch(/tree the patch delivers/);
    expect(describePatchBlocker({ ...READY, name: " " })).toMatch(/volume name/);
    expect(describePatchBlocker({ ...READY, volumeSizeError: "Enter a whole number" })).toBe(
      "Volume size: Enter a whole number"
    );
  });
});
