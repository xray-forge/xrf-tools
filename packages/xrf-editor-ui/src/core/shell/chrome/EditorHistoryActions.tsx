import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { ReactElement, useCallback } from "react";

import { IKeybindCommand, KeybindCommandsService } from "@/core/commands";
import { KeymapService } from "@/core/keybinds";
import { REDO_KEYBIND_COMMAND, UNDO_KEYBIND_COMMAND } from "@/core/shell/commands";
import { toCommandShortcut } from "@/core/shell/menu/components/Menubar";
import { ShellKeybindsService } from "@/core/shell/services/shell-keybinds";

/** Undo and redo for the open document, each naming the step it would move through and its chord. */
export function EditorHistoryActions(): ReactElement {
  const commandsService: KeybindCommandsService = useInjection(KeybindCommandsService);
  const keymapService: KeymapService = useInjection(KeymapService);
  const shellKeybindsService: ShellKeybindsService = useInjection(ShellKeybindsService);

  const onUndo = useCallback(() => commandsService.execute(UNDO_KEYBIND_COMMAND), [commandsService]);

  const onRedo = useCallback(() => commandsService.execute(REDO_KEYBIND_COMMAND), [commandsService]);

  function describe(command: IKeybindCommand, title: string): string {
    const shortcut: Nullable<string> = toCommandShortcut(command, keymapService);

    return shortcut ? `${title} (${shortcut})` : title;
  }

  return (
    <>
      <EditorIconAction
        data-testid={"editor-undo-action"}
        label={UNDO_KEYBIND_COMMAND.label}
        description={describe(UNDO_KEYBIND_COMMAND, shellKeybindsService.undoTitle)}
        icon={UNDO_KEYBIND_COMMAND.icon}
        isDisabled={!shellKeybindsService.canUndo}
        onClick={onUndo}
      />

      <EditorIconAction
        data-testid={"editor-redo-action"}
        label={REDO_KEYBIND_COMMAND.label}
        description={describe(REDO_KEYBIND_COMMAND, shellKeybindsService.redoTitle)}
        icon={REDO_KEYBIND_COMMAND.icon}
        isDisabled={!shellKeybindsService.canRedo}
        onClick={onRedo}
      />
    </>
  );
}
