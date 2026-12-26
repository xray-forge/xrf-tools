import { inject, Injectable } from "@wirestate/core";
import { Nullable } from "@xrf/types";

import { IKeybindCommand, KeybindCommand } from "@/core/commands";
import { ActiveDocumentService, IEditHistory } from "@/core/editing";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { CLOSE_TOOL_KEYBIND_COMMAND, REDO_KEYBIND_COMMAND, UNDO_KEYBIND_COMMAND } from "@/core/shell/commands";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";

/**
 * Handles the shell's keybind commands on every screen.
 */
@Injectable()
export class ShellKeybindsService {
  public constructor(
    private readonly lifecycleService: ToolLifecycleService = inject(ToolLifecycleService),
    private readonly shellToolService: ShellToolService = inject(ShellToolService),
    private readonly activeDocumentService: ActiveDocumentService = inject(ActiveDocumentService)
  ) {}

  /**
   * Whether a tool is open and no running work keeps it open.
   */
  public get canCloseTool(): boolean {
    return !this.lifecycleService.isBusy && this.shellToolService.isToolOpen;
  }

  /**
   * Whether the open document has a step to undo.
   */
  public get canUndo(): boolean {
    return Boolean(this.history?.undoLabel);
  }

  /**
   * Whether the open document has a step to redo.
   */
  public get canRedo(): boolean {
    return Boolean(this.history?.redoLabel);
  }

  /**
   * Undo label with the step it would undo, such as "Undo Move wpn_ak74".
   */
  public get undoTitle(): string {
    return this.nameStep(UNDO_KEYBIND_COMMAND, this.history?.undoLabel ?? null);
  }

  /**
   * Redo label with the step it would redo.
   */
  public get redoTitle(): string {
    return this.nameStep(REDO_KEYBIND_COMMAND, this.history?.redoLabel ?? null);
  }

  private get history(): Nullable<IEditHistory> {
    return this.activeDocumentService.document?.history ?? null;
  }

  /**
   * Returns to all tools, asking first about unsaved work.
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
