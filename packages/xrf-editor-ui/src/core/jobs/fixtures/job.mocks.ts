import { ARCHIVES_JOB_PACK } from "@xrf/ipc/types/xrf-editor-archives";
import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";

/**
 * Creates a running archives pack as the backend lists it, without progress unless patched.
 */
export function mockJobDescription(patch: Partial<JobDescription> = {}): JobDescription {
  return {
    id: "b8f0",
    kind: ARCHIVES_JOB_PACK,
    leaseKeys: ["archives.pack:c:\\out|gamedata"],
    isCancelRequested: false,
    progress: null,
    outcome: null,
    request: null,
    error: null,
    result: null,
    duration: 1000,
    ...patch,
  } as JobDescription;
}
