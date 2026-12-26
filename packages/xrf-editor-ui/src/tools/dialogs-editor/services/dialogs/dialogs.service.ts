import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { dialogsCommands } from "@xrf/ipc/commands/dialogs";
import { DialogProjectDescriptor, DialogProjectMode } from "@xrf/ipc/types/xrf-dialog";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { describeRoots } from "@/core/assets/lib/roots";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { IDialogTreeEntry, toDialogTreeEntries } from "@/tools/dialogs-editor/lib/dialog-tree";

/**
 * Service that owns the open dialogs project; `DialogViewService` holds the dialog shown.
 */
@Injectable()
export class DialogsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly project: SessionRootResource<DialogProjectDescriptor> = new SessionRootResource(this.log, {
    subject: "dialogs project",
    close: dialogsCommands.closeProject,
    restore: dialogsCommands.restoreProject,
  });

  /**
   * Languages of the open project's text, empty when it has none.
   */
  @Computed()
  public get languages(): Array<string> {
    return this.project.value?.languages ?? [];
  }

  /**
   * Every dialog of the open project, with its `<file>\<dialog id>` path.
   */
  @Computed()
  public get entries(): Array<IDialogTreeEntry> {
    return toDialogTreeEntries(this.project.value);
  }

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.project.restore());
  }

  /**
   * Detects the layout of the roots, so the open form can preselect it; null when it is unknown or detection fails.
   */
  public async detectMode(roots: XrayRoots): Promise<Nullable<DialogProjectMode>> {
    try {
      return await dialogsCommands.detectMode(roots);
    } catch (error) {
      this.log.warn("Could not detect dialogs layout:", error);

      return null;
    }
  }

  /**
   * Opens a dialogs project.
   *
   * @param roots - Roots to read the project from.
   * @param mode - Layout of the roots.
   * @returns Whether the project opened.
   */
  @BoundAction()
  public open(roots: XrayRoots, mode: DialogProjectMode): Promise<boolean> {
    return flowResult(
      this.project.open(describeRoots(roots), (sessionId: SessionId) =>
        dialogsCommands.openProject({ sessionId, roots, mode, dialogsPrefix: null, translationsPrefix: null })
      )
    );
  }

  @BoundAction()
  public async close(): Promise<void> {
    await flowResult(this.project.close());
  }
}
