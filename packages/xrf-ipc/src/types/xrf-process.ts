// Auto-generated rust bindings. Do not edit it manually.

/** Memory of one process, in bytes. */
export type ProcessMemory = {
  /**
   * Memory charged to this process alone, resident or not, which a leak grows: the private commit on Windows (Task
   * Manager's "Commit size"), the physical footprint on macOS (Activity Monitor's "Memory").
   */
  committed: number;
  /** Physical memory the process occupies, shared pages included. */
  workingSet: number;
  /** Physical memory no other process shares (Task Manager's "Memory"). Absent on macOS and before Windows 10 1809. */
  privateWorkingSet: number | null;
};
