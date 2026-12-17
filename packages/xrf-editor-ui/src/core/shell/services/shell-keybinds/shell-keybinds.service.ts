import { inject, Injectable } from "@wirestate/core";
import { Nullable } from "@xrf/types";

import { IKeybindCommand, KeybindCommand } from "@/core/commands";
import { ActiveDocumentService, IEditHistory } from "@/core/editing";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { CLOSE_TOOL_KEYBIND_COMMAND, REDO_KEYBIND_COMMAND, UNDO_KEYBIND_COMMAND } from "@/core/shell/commands";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/**
 * Answers the shell's commands, which every screen reaches.
 */
@Injectable()
export class ShellKeybindsService {
  public constructor(
    private readonly lifecycleService: ToolLifecycleService = inject(ToolLifecycleService),
    private readonly shellToolService: ShellToolService = inject(ShellToolService),
    private readonly activeDocumentService: ActiveDocumentService = inject(ActiveDocumentService)
  ) {}

  /** Whether a tool is open and nothing it runs holds it there. */
  public get canCloseTool(): boolean {
    return !this.lifecycleService.isBusy && this.shellToolService.isToolOpen;
  }

  /** Whether the open document has a step to take back. */
  public get canUndo(): boolean {
    return this.history !== null && this.history.undoLabel !== null;
  }

  /** Whether the open document has a step to make again. */
  public get canRedo(): boolean {
    return this.history !== null && this.history.redoLabel !== null;
  }

  /** Undo with the step it would take back: "Undo Move wpn_ak74". */
  public get undoTitle(): string {
    return this.nameStep(UNDO_KEYBIND_COMMAND, this.history?.undoLabel ?? null);
  }

  /** Redo with the step it would make again. */
  public get redoTitle(): string {
    return this.nameStep(REDO_KEYBIND_COMMAND, this.history?.redoLabel ?? null);
  }

  private get history(): Nullable<IEditHistory> {
    return this.activeDocumentService.document?.history ?? null;
  }

  /**
   * Goes back to all tools, once unsaved work is saved or let go.
   */
  @KeybindCommand(CLOSE_TOOL_KEYBIND_COMMAND, { isEnabled: (service: ShellKeybindsService) => service.canCloseTool })
  public closeTool(): void {
    this.lifecycleService.requestLeave(this.shellToolService.close);
  }

  @KeybindCommand(UNDO_KEYBIND_COMMAND, { isEnabled: (service: ShellKeybindsService) => service.canUndo })
  public undo(): void {
    this.history?.undo();
  }

  @KeybindCommand(REDO_KEYBIND_COMMAND, { isEnabled: (service: ShellKeybindsService) => service.canRedo })
  public redo(): void {
    this.history?.redo();
  }

  private nameStep(command: IKeybindCommand, step: Nullable<string>): string {
    return step ? `${command.label} ${step}` : command.label;
  }
}
