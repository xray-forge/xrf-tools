// Auto-generated rust bindings. Do not edit it manually.

/** Total use of all processes below one process. */
export type DescendantUsage = {
  /** Resident memory of every descendant process, at any depth, in bytes. */
  residentMemory: number;
  /** Number of descendant processes; zero on platforms where the webview runs in the host process. */
  processes: number;
};

/** Size and last use of the application's files of one kind. */
export type EditorStorageArea = {
  kind: EditorStorageKind;
  bytes: number;
  files: number;
  /**
   * Newest modification time of the files, in milliseconds since the Unix epoch, or null without files. Reading a
   * cache also updates it.
   */
  lastUsed: number | null;
};

/** Purpose of a file in the application's data directory, decided by its location. */
export enum EEditorStorageKind {
  /** Renderer's compiled pipelines, which it rebuilds when missing. */
  RENDERER_CACHE = "rendererCache",
  /** Every other cache that can be rebuilt. */
  OTHER_CACHES = "otherCaches",
  /** Logs of the last runs. */
  LOGS = "logs",
  /** Backend's preferences. */
  PREFERENCES = "preferences",
  /**
   * Files a tool saves for the user in a separate directory, such as the level viewer's screenshots, sequences and
   * views. The application never removes them.
   */
  SAVED_FILES = "savedFiles",
  /** Any other file. */
  OTHER = "other",
}

/** Every `EEditorStorageKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EditorStorageKind = `${EEditorStorageKind}`;

/** Size of the application's data directory by kind, listing empty kinds too. */
export type EditorStorageUsage = {
  root: string;
  bytes: number;
  areas: Array<EditorStorageArea>;
};

/** Dedicated GPU memory of the application's process, and the share the renderer allocated. */
export type GpuMemoryUsage = {
  /**
   * Bytes the process uses, including DLSS and the driver, as Task Manager's dedicated GPU memory column shows. Absent
   * when the driver does not report it.
   */
  used: number | null;
  /** Bytes the system currently lets the process use; absent when the driver does not report it. */
  budget: number | null;
  /** Bytes allocated by the renderer; absent when the backend does not count them. */
  allocated: number | null;
};

/** Machine and runtime facts that stay the same while the application runs. */
export type HostInfo = {
  /** Tauri version the application was built with. */
  tauriVersion: string;
  /** Installed webview runtime version; absent when it cannot be read, such as on Windows without WebView2. */
  webviewVersion: string | null;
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
  /** Process identifier of the application, as a task manager shows it. */
  pid: number;
};

/** Decision of the page when the user leaves a document or closes the window. */
export enum ELeaveDecision {
  /** Leaving was refused while an operation runs. */
  REFUSED_WHILE_BUSY = "refusedWhileBusy",
  /** Leaving or closing was ignored while an earlier request waits for an answer. */
  IGNORED_WHILE_PENDING = "ignoredWhilePending",
  /** The user was asked about unsaved edits before leaving. */
  ASKED_ABOUT_UNSAVED = "askedAboutUnsaved",
  /** The document was left, with nothing unsaved or with the user's consent. */
  LEFT = "left",
  /** The window was requested to close. */
  EXIT_ASKED = "exitAsked",
  /** The user was asked before closing while an operation runs. */
  ASKED_ABOUT_RUNNING_WORK = "askedAboutRunningWork",
  /** The user chose to close the window while an operation runs. */
  EXITED_WHILE_BUSY = "exitedWhileBusy",
  /** The user chose to stay with unsaved edits. */
  KEPT_OPEN = "keptOpen",
  /** The user chose to keep the window open while an operation runs. */
  KEPT_OPEN_WHILE_BUSY = "keptOpenWhileBusy",
  /** Staying was refused while edits were being saved before leaving. */
  STAY_REFUSED_WHILE_SAVING = "stayRefusedWhileSaving",
  /** Discarding was refused while an operation runs. */
  DISCARD_REFUSED_WHILE_BUSY = "discardRefusedWhileBusy",
  /** Unsaved edits were discarded before leaving. */
  DISCARDED = "discarded",
  /** Saving before leaving was refused: nothing to save, no leave waiting, or an operation running. */
  SAVE_REFUSED = "saveRefused",
  /** Edits are being saved before leaving. */
  SAVING = "saving",
  /** Edits were saved and the document was left. */
  SAVED = "saved",
  /** The save wrote nothing, so the page stayed. */
  SAVE_NOT_WRITTEN = "saveNotWritten",
  /** The save failed, so the page stayed. */
  SAVE_FAILED = "saveFailed",
}

/** Every `ELeaveDecision` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LeaveDecision = `${ELeaveDecision}`;

/** Memory use of the whole machine. */
export type MachineUsage = {
  /** Physical memory used by all processes, in bytes. */
  usedMemory: number;
  /**
   * Physical memory available for new allocations, in bytes. It includes cache the system can reclaim, so it is not
   * the total minus the used memory.
   */
  availableMemory: number;
};

/** Memory of the application, its webview and its GPU use at one instant. */
export type MemoryUsage = {
  /** Memory of the backend process. */
  application: ProcessMemory;
  /** Memory of every running webview process, in the order WebView2 lists them. */
  webview: Array<WebviewProcessMemory>;
  /** GPU memory of the application; absent while no renderer runs. */
  gpu: GpuMemoryUsage | null;
};

/** Kind of a path on disk, for a form field to show before a command runs. */
export type PathDescription = {
  kind: PathKind;
  /** Number of entries directly inside a directory; absent for other kinds and for a directory that cannot be listed. */
  entryCount: number | null;
};

/** Kind of a path on disk. */
export enum EPathKind {
  MISSING = "missing",
  FILE = "file",
  DIRECTORY = "directory",
}

/** Every `EPathKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type PathKind = `${EPathKind}`;

/** Memory of one process, in bytes. */
export type ProcessMemory = {
  /** Private commit: memory charged to this process alone, resident or not. */
  committed: number;
  /** Working set: physical memory the process occupies, shared pages included. */
  workingSet: number;
  /**
   * Private working set: resident pages no other process shares, as Task Manager's Memory column shows. Absent before
   * Windows 10 1809.
   */
  privateWorkingSet: number | null;
};

/** Memory use of one process. */
export type ProcessUsage = {
  /** Physical memory the process occupies, in bytes. */
  residentMemory: number;
  /** Reserved address space in bytes, often several times the resident memory and no measure of real cost. */
  virtualMemory: number;
};

/** One reading of the application's memory use and run time. */
export type RuntimeSnapshot = {
  /** Start time of the process, in milliseconds since the Unix epoch. */
  startedAt: number;
  /** Run time in milliseconds, from a monotonic clock. */
  uptime: number;
  /** Use of the backend process. */
  process: ProcessUsage;
  /** Use of the processes below it, which are the webview's. */
  descendants: DescendantUsage;
  /** Use of the whole machine, for comparison. */
  machine: MachineUsage;
};

/** Level of a webview record; debug is the most verbose. */
export enum EUiLogLevel {
  ERROR = "error",
  WARN = "warn",
  INFO = "info",
  DEBUG = "debug",
}

/** Every `EUiLogLevel` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type UiLogLevel = `${EUiLogLevel}`;

/** One webview log record. */
export type UiLogRecord = {
  level: UiLogLevel;
  /** Scope of the logger, written under the target `xrf_ui::<scope>`; an empty one is written under `xrf_ui`. */
  scope: string;
  /** Time the webview logged the record, in milliseconds since the Unix epoch. */
  time: number;
  /** Text of the record, which may have several lines. */
  message: string;
};

/** Role of a webview process, as WebView2 names it (`COREWEBVIEW2_PROCESS_KIND`). */
export enum EWebviewProcessKind {
  /** Browser process, which owns the others. */
  BROWSER = "browser",
  /** Page and its workers, with the script heaps and array buffers. */
  RENDERER = "renderer",
  /** GPU driver work of the page: compositing and canvases. */
  GPU = "gpu",
  /** Service process, such as the network or audio service. */
  UTILITY = "utility",
  /** Sandbox helper, which starts the other processes. */
  SANDBOX_HELPER = "sandboxHelper",
  /** Plugin host, which this application never uses. */
  PPAPI_PLUGIN = "ppapiPlugin",
  /** Plugin broker, which this application never uses. */
  PPAPI_BROKER = "ppapiBroker",
  /** Kind this build does not know. */
  OTHER = "other",
}

/** Every `EWebviewProcessKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WebviewProcessKind = `${EWebviewProcessKind}`;

/** Memory of one webview process. */
export type WebviewProcessMemory = {
  kind: WebviewProcessKind;
  /** Process identifier, as a task manager shows it. */
  pid: number;
  memory: ProcessMemory;
};
