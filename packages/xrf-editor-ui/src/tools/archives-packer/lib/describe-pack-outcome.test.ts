import { describe, expect, it } from "@jest/globals";
import { ArchivePackConfig, ArchivePackResult } from "@xrf/ipc/types/xrf-archive-pack";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

import { describePackOutcome } from "./describe-pack-outcome";

const CONFIG: ArchivePackConfig = {
  source: "C:\\work\\gamedata",
  destination: "C:\\work\\db",
  name: "gamedata",
} as ArchivePackConfig;

function result(patch: Partial<ArchivePackResult> = {}): ArchivePackResult {
  return { outcome: "completed", volumes: [], volumesOpened: [], ...patch } as ArchivePackResult;
}

function outcome(patch: Partial<IJobOutcome<ArchivePackResult>>): IJobOutcome<ArchivePackResult> {
  return { isCancelRequested: false, result: null, error: null, ...patch };
}

describe("describePackOutcome", () => {
  it("reports a finished pack as a success naming both ends", () => {
    const notification: IJobNotice = describePackOutcome(CONFIG, outcome({ result: result() }));

    expect(notification.severity).toBe(ENotificationSeverity.SUCCESS);
    expect(notification.details).toContain("C:\\work\\gamedata");
    expect(notification.details).toContain("C:\\work\\db");
  });

  it("reports a failure with the reason rather than the destination", () => {
    const notification: IJobNotice = describePackOutcome(
      CONFIG,
      outcome({ error: new Error("volume cap refuses particles.xr") })
    );

    expect(notification.severity).toBe(ENotificationSeverity.ERROR);
    expect(notification.details).toContain("volume cap refuses particles.xr");
  });

  it("warns about a cancelled pack that published nothing without sending anyone looking for residue", () => {
    // A stopped run removes the volumes it made, unless it was allowed to replace an existing set.
    const notification: IJobNotice = describePackOutcome(
      CONFIG,
      outcome({ isCancelRequested: true, result: result({ outcome: "cancelled" }) })
    );

    expect(notification.severity).toBe(ENotificationSeverity.WARNING);
    expect(notification.details).toContain(CONFIG.destination);
    expect(notification.details).toContain("as it was");
  });

  it("warns about a cancelled forced pack and names every volume it left behind", () => {
    // A run allowed to replace a set cannot tell its volumes from the ones it replaced, so it deletes nothing.
    const notification: IJobNotice = describePackOutcome(
      CONFIG,
      outcome({
        isCancelRequested: true,
        result: result({
          outcome: "cancelled",
          volumes: ["C:\\work\\db\\gamedata.db0"],
          volumesOpened: ["C:\\work\\db\\gamedata.db0", "C:\\work\\db\\gamedata.db1"],
        }),
      })
    );

    expect(notification.severity).toBe(ENotificationSeverity.WARNING);
    expect(notification.details).toContain("C:\\work\\db\\gamedata.db0");
    expect(notification.details).toContain("C:\\work\\db\\gamedata.db1");
  });

  it("reads the outcome off the result rather than off the cancel request", () => {
    // The run can finish before it sees the request, and the set is then whole.
    const notification: IJobNotice = describePackOutcome(
      CONFIG,
      outcome({ isCancelRequested: true, result: result() })
    );

    expect(notification.severity).toBe(ENotificationSeverity.SUCCESS);
  });
});
