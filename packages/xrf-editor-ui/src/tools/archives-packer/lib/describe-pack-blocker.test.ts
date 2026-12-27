import { describe, expect, it } from "@jest/globals";

import { describePackBlocker, IPackReadiness } from "@/tools/archives-packer/lib/describe-pack-blocker";

const READY: IPackReadiness = { destination: "out", isBusy: false, source: "gamedata", volumeSizeError: null };

describe("describePackBlocker", () => {
  it("names the reason that applies", () => {
    expect(describePackBlocker(READY)).toBeNull();
    expect(describePackBlocker({ ...READY, isBusy: true })).toMatch(/running/);
    expect(describePackBlocker({ ...READY, source: null })).toMatch(/source and an output/);
    expect(describePackBlocker({ ...READY, volumeSizeError: "Enter a whole number" })).toBe(
      "Volume size: Enter a whole number"
    );
  });
});
