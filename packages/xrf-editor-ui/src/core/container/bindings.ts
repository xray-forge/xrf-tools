import { Binding } from "@wirestate/core";
import {
  IpcMetricsService,
  SESSION_TOOL,
  SessionChangesService,
  SessionScopeService,
  SHELL_SESSION_TOOL,
} from "@xrf/ipc/session";

import { AudioSettingsService } from "@/core/audio/services/audio-settings.service";
import { KeybindCommandsService } from "@/core/commands";
import { ROOT_KEYBIND_COMMANDS } from "@/core/container/root-commands";
import { RuntimeUsageService } from "@/core/diagnostics/services/runtime-usage.service";
import { ActiveDocumentService } from "@/core/editing";
import { HelpService } from "@/core/help/services/help.service";
import { HOME_KEYBIND_COMMANDS } from "@/core/home/commands";
import { HOME_HELP } from "@/core/home/help";
import { JobsService } from "@/core/jobs/services/jobs.service";
import { KEYMAP_ROOT_COMMANDS } from "@/core/keybinds/lib/keymap-root-commands";
import { KeymapService } from "@/core/keybinds/services/keymap.service";
import { ErrorCaptureService } from "@/core/notifications/services/error-capture";
import { NotificationsService } from "@/core/notifications/services/notifications";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { RenderMemoryService } from "@/core/render/services/render-memory";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { HOME_SCREEN } from "@/core/routing/home-screen";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { SettingsService } from "@/core/settings/services/settings.service";
import { SettingsAboutService } from "@/core/settings-dialog/services/settings-about";
import { SettingsDialogService } from "@/core/settings-dialog/services/settings-dialog";
import { SettingsStorageService } from "@/core/settings-dialog/services/settings-storage";
import { ShellContributionsService } from "@/core/shell/services/shell-contributions";
import { ShellKeybindsService } from "@/core/shell/services/shell-keybinds";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/**
 * The services the root container binds, which every tool resolves through. The shell's own openings are held
 * in its scope; each tool's container binds a scope of its own over it.
 */
export const ROOT_BINDINGS: ReadonlyArray<Binding> = [
  { token: SESSION_TOOL, value: SHELL_SESSION_TOOL },
  { token: KEYMAP_ROOT_COMMANDS, value: ROOT_KEYBIND_COMMANDS },
  { token: HOME_SCREEN, value: { help: HOME_HELP, keybindCommands: HOME_KEYBIND_COMMANDS } },
  SessionScopeService,
  ActiveDocumentService,
  AudioSettingsService,
  ErrorCaptureService,
  HelpService,
  IpcMetricsService,
  JobsService,
  KeybindCommandsService,
  KeymapService,
  NotificationsService,
  RenderDeviceService,
  RenderMemoryService,
  RenderSettingsService,
  RuntimeUsageService,
  SessionChangesService,
  SettingsAboutService,
  SettingsDialogService,
  SettingsService,
  SettingsStorageService,
  ShellContributionsService,
  ShellKeybindsService,
  ShellToolService,
  ToolLifecycleService,
];
