// Auto-generated rust bindings. Do not edit it manually.

/** Machine facts that stay the same while the application runs. */
export type MachineInfo = {
  /** Name of the operating system, such as `Windows` or `Ubuntu`. */
  osName: string | null;
  /** Version of the operating system. */
  osVersion: string | null;
  /** Kernel version, which on Windows is the build number. */
  kernelVersion: string | null;
  /** Architecture of the processor, which can differ from the application's build target. */
  arch: string;
  /** Number of logical processors, which sizes the worker pool; zero when it cannot be read. */
  cpuCount: number;
  /** Number of physical cores; absent when the platform does not report it. */
  physicalCoreCount: number | null;
  /** Physical memory of the machine in bytes; zero when it cannot be read. */
  totalMemory: number;
};
