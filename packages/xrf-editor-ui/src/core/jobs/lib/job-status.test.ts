import { describe, expect, it } from "@jest/globals";
import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";

import { describeJobStatus } from "./job-status";

function job(patch: Partial<JobDescription>): JobDescription {
  return { outcome: null, isCancelRequested: false, ...patch } as JobDescription;
}

describe("describeJobStatus", () => {
  it("says a live job is running, or stopping once asked to", () => {
    expect(describeJobStatus(job({}))).toEqual({ color: "text.secondary", label: "running" });
    expect(describeJobStatus(job({ isCancelRequested: true }))).toEqual({ color: "text.secondary", label: "stopping" });
  });

  it("paints how a job ended, a stopped one neutral", () => {
    expect(describeJobStatus(job({ outcome: "completed" })).color).toBe("success.main");
    expect(describeJobStatus(job({ outcome: "failed" })).color).toBe("error.main");
    expect(describeJobStatus(job({ outcome: "cancelled" }))).toEqual({
      color: "text.secondary",
      label: "cancelled",
    });
  });
});
