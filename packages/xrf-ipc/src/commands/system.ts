// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { BuildInfo } from "#/types/xrf-build-info";
import { AppCacheEviction, AppCachePolicy } from "#/types/xrf-cache";
import {
  EditorStorageUsage,
  EEditorStorageKind,
  ELeaveDecision,
  HostInfo,
  MemoryUsage,
  PathDescription,
  RuntimeSnapshot,
  UiLogLevel,
  UiLogRecord,
} from "#/types/xrf-editor-system";
import { EnvFlagReading } from "#/types/xrf-env-flags";

/** The wire name of every command of the `system` plugin. */
export enum ESystemCommand {
  APPROVE_WINDOW_CLOSE = "plugin:system|approve_window_close",
  CLEAR_EDITOR_STORAGE = "plugin:system|clear_editor_storage",
  DESCRIBE_PATH = "plugin:system|describe_path",
  GET_APP_DATA_ROOT = "plugin:system|get_app_data_root",
  GET_EDITOR_STORAGE = "plugin:system|get_editor_storage",
  GET_BUILD_INFO = "plugin:system|get_build_info",
  GET_DEFAULT_OUTPUT_ROOT = "plugin:system|get_default_output_root",
  GET_ENVIRONMENT_FLAGS = "plugin:system|get_environment_flags",
  GET_HOST_INFO = "plugin:system|get_host_info",
  GET_MEMORY_USAGE = "plugin:system|get_memory_usage",
  GET_RUNTIME_SNAPSHOT = "plugin:system|get_runtime_snapshot",
  GET_UI_LOG_LEVEL = "plugin:system|get_ui_log_level",
  REPORT_LEAVE_DECISION = "plugin:system|report_leave_decision",
  REVEAL_PATH = "plugin:system|reveal_path",
  REVEAL_WINDOW = "plugin:system|reveal_window",
  PRUNE_APP_CACHE = "plugin:system|prune_app_cache",
  WRITE_UI_LOG = "plugin:system|write_ui_log",
}

/** Commands */
export const systemCommands = {
  /** Approves the next close of the invoking window, once its page has agreed to it. */
  approveWindowClose: () => __TAURI_INVOKE<void>(ESystemCommand.APPROVE_WINDOW_CLOSE),
  /** Deletes the application's files of a kind it can rebuild. Only the renderer's cache is one; other kinds are refused. */
  clearEditorStorage: (kind: EEditorStorageKind) => __TAURI_INVOKE<null>(ESystemCommand.CLEAR_EDITOR_STORAGE, { kind }),
  /** Describes a path: missing, a file, or a directory with its number of entries. */
  describePath: (path: string) => __TAURI_INVOKE<PathDescription>(ESystemCommand.DESCRIBE_PATH, { path }),
  /** Returns the directory of the application's files, such as its logs: the first candidate with a Unicode path. */
  getAppDataRoot: () => __TAURI_INVOKE<string>(ESystemCommand.GET_APP_DATA_ROOT),
  /** Measures the files in the application's data directory, by kind. */
  getEditorStorage: () => __TAURI_INVOKE<EditorStorageUsage>(ESystemCommand.GET_EDITOR_STORAGE),
  /** Returns the version and build details of the running application. */
  getBuildInfo: () => __TAURI_INVOKE<BuildInfo>(ESystemCommand.GET_BUILD_INFO),
  /** Returns the directory tools write to when no output directory is configured. */
  getDefaultOutputRoot: () => __TAURI_INVOKE<string>(ESystemCommand.GET_DEFAULT_OUTPUT_ROOT),
  /** Lists every environment variable the application reads, with its value in this run. */
  getEnvironmentFlags: () => __TAURI_INVOKE<Array<EnvFlagReading>>(ESystemCommand.GET_ENVIRONMENT_FLAGS),
  /** Returns the machine and runtime versions the application runs on. */
  getHostInfo: () => __TAURI_INVOKE<HostInfo>(ESystemCommand.GET_HOST_INFO),
  /** Returns the memory of the application, its webview processes and the GPU, or null on a platform other than Windows. */
  getMemoryUsage: () => __TAURI_INVOKE<MemoryUsage | null>(ESystemCommand.GET_MEMORY_USAGE),
  /** Returns the application's current memory use and its run time. */
  getRuntimeSnapshot: () => __TAURI_INVOKE<RuntimeSnapshot>(ESystemCommand.GET_RUNTIME_SNAPSHOT),
  /**
   * Returns the most verbose level at which any webview record can be written, or null when none is.
   *
   * The page drops records below it before sending. The backend filters each received record again by its scope.
   */
  getUiLogLevel: () => __TAURI_INVOKE<UiLogLevel | null>(ESystemCommand.GET_UI_LOG_LEVEL),
  /** Logs the page's decision about leaving a document or closing the window. */
  reportLeaveDecision: (decision: ELeaveDecision, unsaved: number) =>
    __TAURI_INVOKE<void>(ESystemCommand.REPORT_LEAVE_DECISION, { decision, unsaved }),
  /** Shows an existing path in the system's file manager. */
  revealPath: (path: string) => __TAURI_INVOKE<null>(ESystemCommand.REVEAL_PATH, { path }),
  /** Shows the invoking window once its page has drawn the first screen; does nothing when it is already shown. */
  revealWindow: () => __TAURI_INVOKE<null>(ESystemCommand.REVEAL_WINDOW),
  /**
   * Prunes the application's caches by `policy`: entries unused past its age first, then the least recently used past
   * its size.
   *
   * Nothing is pruned when a prune already ran within the day, unless `is_forced`.
   */
  pruneAppCache: (policy: AppCachePolicy, isForced: boolean) =>
    __TAURI_INVOKE<AppCacheEviction>(ESystemCommand.PRUNE_APP_CACHE, { policy, isForced }),
  /**
   * Writes a batch of webview records to this run's UI log, in order, filtering each by the backend's rules. A batch of
   * more than 512 records is refused whole.
   */
  writeUiLog: (records: Array<UiLogRecord>) => __TAURI_INVOKE<null>(ESystemCommand.WRITE_UI_LOG, { records }),
};

/** What each command of the `system` plugin takes and resolves to, keyed by its wire name. */
export interface ISystemCommandSignatures {
  [ESystemCommand.APPROVE_WINDOW_CLOSE]: IIpcCommandSignature<typeof systemCommands.approveWindowClose, []>;
  [ESystemCommand.CLEAR_EDITOR_STORAGE]: IIpcCommandSignature<typeof systemCommands.clearEditorStorage, ["kind"]>;
  [ESystemCommand.DESCRIBE_PATH]: IIpcCommandSignature<typeof systemCommands.describePath, ["path"]>;
  [ESystemCommand.GET_APP_DATA_ROOT]: IIpcCommandSignature<typeof systemCommands.getAppDataRoot, []>;
  [ESystemCommand.GET_EDITOR_STORAGE]: IIpcCommandSignature<typeof systemCommands.getEditorStorage, []>;
  [ESystemCommand.GET_BUILD_INFO]: IIpcCommandSignature<typeof systemCommands.getBuildInfo, []>;
  [ESystemCommand.GET_DEFAULT_OUTPUT_ROOT]: IIpcCommandSignature<typeof systemCommands.getDefaultOutputRoot, []>;
  [ESystemCommand.GET_ENVIRONMENT_FLAGS]: IIpcCommandSignature<typeof systemCommands.getEnvironmentFlags, []>;
  [ESystemCommand.GET_HOST_INFO]: IIpcCommandSignature<typeof systemCommands.getHostInfo, []>;
  [ESystemCommand.GET_MEMORY_USAGE]: IIpcCommandSignature<typeof systemCommands.getMemoryUsage, []>;
  [ESystemCommand.GET_RUNTIME_SNAPSHOT]: IIpcCommandSignature<typeof systemCommands.getRuntimeSnapshot, []>;
  [ESystemCommand.GET_UI_LOG_LEVEL]: IIpcCommandSignature<typeof systemCommands.getUiLogLevel, []>;
  [ESystemCommand.REPORT_LEAVE_DECISION]: IIpcCommandSignature<
    typeof systemCommands.reportLeaveDecision,
    ["decision", "unsaved"]
  >;
  [ESystemCommand.REVEAL_PATH]: IIpcCommandSignature<typeof systemCommands.revealPath, ["path"]>;
  [ESystemCommand.REVEAL_WINDOW]: IIpcCommandSignature<typeof systemCommands.revealWindow, []>;
  [ESystemCommand.PRUNE_APP_CACHE]: IIpcCommandSignature<typeof systemCommands.pruneAppCache, ["policy", "isForced"]>;
  [ESystemCommand.WRITE_UI_LOG]: IIpcCommandSignature<typeof systemCommands.writeUiLog, ["records"]>;
}
