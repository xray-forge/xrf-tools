import { InjectionToken } from "@wirestate/core";

import { IKeybindCommand } from "@/core/commands";

/**
 * Commands reachable from every screen.
 *
 * Bound at the composition root, because the domains that declare them (the shell, the settings dialog, help) depend on
 * the keymap.
 */
export const KEYMAP_ROOT_COMMANDS: InjectionToken<ReadonlyArray<IKeybindCommand>> = new InjectionToken<
  ReadonlyArray<IKeybindCommand>
>("KEYMAP_ROOT_COMMANDS");
