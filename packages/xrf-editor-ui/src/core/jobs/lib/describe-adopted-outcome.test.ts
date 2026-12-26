import { describe, expect, it } from "@jest/globals";

import { ENotificationSeverity } from "@/core/notifications/lib";

import { describeAdoptedOutcome } from "./describe-adopted-outcome";
import { IJobState } from "./jobs-types";

const JOB: IJobState = {
  id: "b8f0",
  kind: "archives.pack",
  progress: null,
  request: null,
  isCancelRequested: false,
  isAdopted: true,
};

describe("describeAdoptedOutcome", () => {
  it("reports a completed run as a success", () => {
    expect(describeAdoptedOutcome(JOB, "completed", null).severity).toBe(ENotificationSeverity.SUCCESS);
  });

  it("reports a cancelled run as information", () => {
    expect(describeAdoptedOutcome(JOB, "cancelled", null).severity).toBe(ENotificationSeverity.INFO);
  });

  it("reports a failed run with the reason the backend recorded", () => {
    const notification = describeAdoptedOutcome(JOB, "failed", "volume cap refuses particles.xr");

    expect(notification.severity).toBe(ENotificationSeverity.ERROR);
    expect(notification.details).toContain("volume cap refuses particles.xr");
  });

  it("says the outcome is unknown rather than guessing at one", () => {
    // The job finished and left the retained listing, so its outcome is unknown.
    const notification = describeAdoptedOutcome(JOB, null, null);

    expect(notification.severity).toBe(ENotificationSeverity.INFO);
    expect(notification.details).toContain("no longer recorded");
  });

  it("names the work rather than the kind that addressed it", () => {
    expect(describeAdoptedOutcome(JOB, "completed", null).details).toContain("Archive packing");
  });

  it("falls back to the kind a build does not know", () => {
    // A newer backend can list a kind this build does not know.
    const notice = describeAdoptedOutcome({ ...JOB, kind: "levels.compile" }, "completed", null);

    expect(notice.details).toContain("levels.compile");
  });
});
