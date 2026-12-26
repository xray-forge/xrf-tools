import { describe, expect, it } from "@jest/globals";
import { ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";

import { describePatchHeadline } from "./describe-patch-headline";

function result(patch: Partial<ArchivePatchResult> = {}): ArchivePatchResult {
  return {
    outcome: "completed",
    added: [],
    modified: [],
    publication: { kind: "compared" },
    ...patch,
  } as ArchivePatchResult;
}

describe("describePatchHeadline", () => {
  it("reports two equal worlds only when the comparison finished", () => {
    expect(describePatchHeadline(result())).toBe("Nothing differs between the two worlds");
    expect(describePatchHeadline(result({ outcome: "cancelled" }))).toContain("Nothing was published");
  });

  it("counts the volumes a stopped forced patch left", () => {
    const headline: string = describePatchHeadline(
      result({
        outcome: "cancelled",
        publication: { kind: "published", volumesOpened: ["C:\\out\\patch.db0"] } as never,
      })
    );

    expect(headline).toContain("1 incomplete volume(s) were left");
  });
});
