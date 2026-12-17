import { describe, expect, it } from "@jest/globals";
import { CaptureOutcome } from "@xrf/ipc/types/xrf-editor-render";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

import { describeLevelCaptureOutcome } from "./describe-level-capture-outcome";

const PATH: string = "appdata/level-viewer/screenshots/map_zaton-20261021-101500.png";

function outcome(patch: Partial<IJobOutcome<CaptureOutcome>>): IJobOutcome<CaptureOutcome> {
  return { isCancelRequested: false, result: null, error: null, ...patch };
}

describe("describeLevelCaptureOutcome", () => {
  it("reports a map by its size, as a success naming the file", () => {
    const notice: IJobNotice = describeLevelCaptureOutcome(
      PATH,
      outcome({ result: { outcome: "completed", width: 2048, height: 1024 } })
    );

    expect(notice).toMatchObject({ details: PATH, severity: ENotificationSeverity.SUCCESS });
    expect(notice.title).toBe("Captured a 2048 × 1024 level map");
  });

  it("reports a stopped capture as information, saying nothing was written", () => {
    const notice: IJobNotice = describeLevelCaptureOutcome(
      PATH,
      outcome({ isCancelRequested: true, result: { outcome: "cancelled", width: 0, height: 0 } })
    );

    expect(notice.severity).toBe(ENotificationSeverity.INFO);
    expect(notice.details).toContain("every tile is back");
  });

  it("reports a failure with the reason", () => {
    const notice: IJobNotice = describeLevelCaptureOutcome(PATH, outcome({ error: new Error("the device was lost") }));

    expect(notice.severity).toBe(ENotificationSeverity.ERROR);
    expect(notice.title).toBe("Could not capture the level map");
    expect(notice.details).toContain("the device was lost");
  });
});
