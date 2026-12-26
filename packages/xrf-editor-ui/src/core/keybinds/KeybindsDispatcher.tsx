import { useInjection } from "@wirestate/react";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { ReactElement, useEffect } from "react";

import { IKeybindCommand, KeybindCommandsService } from "@/core/commands";
import { resolveKeybinding } from "@/core/keybinds/lib/keymap";
import { KeymapService } from "@/core/keybinds/services/keymap.service";
import { SettingsService } from "@/core/settings/services/settings.service";
import { isModalOpen } from "@/lib/dom/modal";
import { isTextEntryTarget } from "@/lib/dom/text-entry";

/**
 * Runs the command bound to each key pressed anywhere in the window.
 */
export function KeybindsDispatcher(): ReactElement {
  const commandsService: KeybindCommandsService = useInjection(KeybindCommandsService);
  const keymapService: KeymapService = useInjection(KeymapService);
  const settingsService: SettingsService = useInjection(SettingsService);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent): void {
      if (event.defaultPrevented) {
        return;
      }

      // Read per event, so the listener attaches once and still sees the current tool and bindings.
      const command: Nullable<IKeybindCommand> = resolveKeybinding(
        keymapService.keymap,
        event,
        isTextEntryTarget(event.target)
      );

      if (!command) {
        return;
      }

      if (command.isNativeInText) {
        event.preventDefault();
      }

      // A held key repeats, and most commands must run once per press.
      if (event.repeat && !command.isRepeatable) {
        return;
      }

      // An open modal or menu blocks the tool behind it from shortcuts as well. Checked only after a chord matched,
      // because it queries the document.
      if (isModalOpen()) {
        return;
      }

      // Any other command consumes the key only when it ran, so the webview still gets a key whose command is refused
      // or unimplemented.
      if (commandsService.execute(command)) {
        event.preventDefault();
      } else if (settingsService.isDevModeEnabled && !commandsService.isImplemented(command)) {
        // A refusing guard is normal, so only an unimplemented command is logged.
        Logger.warn("Keybind resolved to a command nothing implements:", command.id, command.chords);
      }
    }

    window.addEventListener("keydown", onKeyDown);

    return () => window.removeEventListener("keydown", onKeyDown);
  }, [commandsService, keymapService, settingsService]);

  return <></>;
}
