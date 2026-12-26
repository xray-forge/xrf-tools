import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { dialogsCommands } from "@xrf/ipc/commands/dialogs";
import { DialogDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { CommandOperation } from "@/core/operations/lib/command-operation";
import { IDialogTreeEntry } from "@/tools/dialogs-editor/lib/dialog-tree";
import { DialogsService } from "@/tools/dialogs-editor/services/dialogs";

/**
 * File and id of the selected dialog.
 */
export interface IDialogSelection {
  logicalPath: string;
  id: string;
}

/**
 * Selection, inspected node and language, chosen in one opening of a project.
 */
interface IDialogView {
  /** Session the view was chosen in; another session starts with an empty view. */
  sessionId: Nullable<SessionId>;
  selection: Nullable<IDialogSelection>;
  /** Node the inspector describes. */
  inspectedNodeId: Nullable<string>;
  /** Language chosen for phrase text, or null while none is chosen. */
  language: Nullable<string>;
}

/**
 * Service that holds the dialog shown, its inspected node and its language.
 *
 * The view belongs to the project it was chosen in, so another project starts without it.
 */
@Injectable()
export class DialogViewService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Read of the selected dialog. */
  private readonly read: CommandOperation<DialogDescriptor> = new CommandOperation(this.log);

  @Observable()
  private view: IDialogView = { inspectedNodeId: null, language: null, selection: null, sessionId: null };

  /** Session the last read was made in. */
  @Observable()
  private readFor: Nullable<SessionId> = null;

  public constructor(private readonly dialogsService: DialogsService = inject(DialogsService)) {}

  /**
   * Read of the selected dialog, idle when it was made in another session.
   */
  @Computed()
  public get dialog(): AsyncState<DialogDescriptor> {
    return this.readFor !== null && this.readFor === this.dialogsService.project.sessionId
      ? this.read.state
      : AsyncState.idle();
  }

  @Computed()
  public get selection(): Nullable<IDialogSelection> {
    return this.held.selection;
  }

  /**
   * Node the inspector describes, or null when none is picked.
   */
  @Computed()
  public get inspectedNodeId(): Nullable<string> {
    return this.held.inspectedNodeId;
  }

  /**
   * Language chosen for phrase text, or null while none is chosen.
   */
  @Computed()
  public get language(): Nullable<string> {
    return this.held.language;
  }

  /**
   * Language of the dialog shown. Before one is read it is the chosen language or the project's first, or null when the
   * project has no text.
   */
  @Computed()
  public get resolvedLanguage(): Nullable<string> {
    return this.dialog.value?.language ?? this.language ?? this.dialogsService.languages[0] ?? null;
  }

  /**
   * Tree path of the selected dialog, or null when nothing is selected or the project does not hold it.
   */
  @Computed()
  public get selectedPath(): Nullable<string> {
    const selection: Nullable<IDialogSelection> = this.selection;

    if (!selection) {
      return null;
    }

    return (
      this.dialogsService.entries.find(
        (it: IDialogTreeEntry) => it.payload.id === selection.id && it.payload.logicalPath === selection.logicalPath
      )?.path ?? null
    );
  }

  /**
   * View of the current project, empty when it was chosen in another session.
   */
  @Computed()
  private get held(): IDialogView {
    const sessionId: Nullable<SessionId> = this.dialogsService.project.sessionId;

    return this.view.sessionId === sessionId
      ? this.view
      : { inspectedNodeId: null, language: null, selection: null, sessionId };
  }

  /**
   * Selects a dialog and reads its phrases, superseding an earlier read.
   *
   * The selection changes before the read, so the tree highlights the dialog at once.
   */
  @LatestFlow("dialog")
  public *selectDialog(logicalPath: string, id: string): TFlow {
    const held: IDialogView = this.held;
    const sessionId: Nullable<SessionId> = held.sessionId;

    if (!sessionId) {
      return;
    }

    // A language switch reads the same dialog again; it stays drawn and inspected meanwhile, so the inspector does not
    // close.
    const isSame: boolean = held.selection?.logicalPath === logicalPath && held.selection.id === id;

    this.view = { ...held, inspectedNodeId: isSame ? held.inspectedNodeId : null, selection: { id, logicalPath } };
    this.readFor = sessionId;

    if (!isSame) {
      this.read.reset();
    }

    yield* this.read.run({
      name: "Read dialog",
      subject: `${logicalPath} ${id}`,
      command: () => dialogsCommands.getDialog({ sessionId, logicalPath, id, language: held.language }),
      failure: "Could not read the dialog",
    });
  }

  /**
   * Closes the dialog, keeping the project open.
   */
  @BoundAction()
  public clearSelection(): void {
    cancelFlow(this, "dialog");

    this.read.reset();
    this.view = { ...this.held, inspectedNodeId: null, selection: null };
  }

  /**
   * Selects the node the inspector describes, or none.
   */
  @BoundAction()
  public inspectNode(nodeId: Nullable<string>): void {
    this.view = { ...this.held, inspectedNodeId: nodeId };
  }

  /**
   * Changes the language of phrase text and reads the selected dialog again.
   */
  @BoundAction()
  public setLanguage(language: Nullable<string>): void {
    this.view = { ...this.held, language };

    const selection: Nullable<IDialogSelection> = this.selection;

    if (selection) {
      void flowResult(this.selectDialog(selection.logicalPath, selection.id));
    }
  }
}
