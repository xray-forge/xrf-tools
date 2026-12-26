// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { JobDescription } from "#/types/xrf-editor-core";
import { JobProgress } from "#/types/xrf-job";

/** The wire name of every command of the `jobs` plugin. */
export enum EJobsCommand {
  ATTACH = "plugin:jobs|attach",
  CANCEL = "plugin:jobs|cancel",
  LIST = "plugin:jobs|list",
}

/** Commands */
export const jobsCommands = {
  /** Sends a running job's progress to this page from now on, and returns whether the job is running. */
  attach: (id: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<boolean>(EJobsCommand.ATTACH, { id, progress }),
  /**
   * Cancels a job at its next safe boundary, and returns whether it was running.
   *
   * A cancellation for a job that has not started yet is kept and applied when it starts.
   */
  cancel: (id: string) => __TAURI_INVOKE<boolean>(EJobsCommand.CANCEL, { id }),
  /** Lists every running job and the last few finished ones. */
  list: () => __TAURI_INVOKE<Array<JobDescription>>(EJobsCommand.LIST),
};

/** What each command of the `jobs` plugin takes and resolves to, keyed by its wire name. */
export interface IJobsCommandSignatures {
  [EJobsCommand.ATTACH]: IIpcCommandSignature<typeof jobsCommands.attach, ["id", "progress"]>;
  [EJobsCommand.CANCEL]: IIpcCommandSignature<typeof jobsCommands.cancel, ["id"]>;
  [EJobsCommand.LIST]: IIpcCommandSignature<typeof jobsCommands.list, []>;
}
