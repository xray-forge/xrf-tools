import { Channel } from "@tauri-apps/api/core";
import { JobProgress } from "@xrf/ipc/types/xrf-job";

/**
 * Backend job of a viewport capture: its id and the channel for its progress.
 */
export interface ILevelRenderJob {
  id: string;
  progress: Channel<JobProgress>;
}
