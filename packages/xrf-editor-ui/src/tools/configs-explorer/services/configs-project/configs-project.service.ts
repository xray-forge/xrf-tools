import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { ConfigsProjectDescriptor } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxInventoryFile } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/**
 * Service that owns the open configs project, whose reads use `project.sessionId`.
 *
 * A failed replacement keeps the current project.
 */
@Injectable()
export class ConfigsProjectService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly project: SessionRootResource<ConfigsProjectDescriptor> = new SessionRootResource(this.log, {
    subject: "configs project",
    close: configsCommands.closeProject,
    restore: configsCommands.restoreProject,
  });

  /**
   * Whether a project is open.
   */
  @Computed()
  public get isOpen(): boolean {
    return this.project.value !== null;
  }

  /**
   * Every config of the open project, or none when nothing is open.
   */
  @Computed()
  public get files(): Array<LtxInventoryFile> {
    return this.project.value?.inventory.files ?? [];
  }

  /**
   * Restores the project the backend still holds, so a window reload does not close it.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.project.restore());
  }

  /**
   * Opens a configs tree.
   *
   * @param root - Filesystem path of a configs directory or a game installation.
   * @param isDltx - Whether to resolve with the DLTX patch dialect.
   * @param prefix - Logical subtree holding the configs, or null for the whole root.
   * @returns Whether the project opened.
   */
  @BoundAction()
  public open(root: string, isDltx: boolean, prefix: Nullable<string> = null): Promise<boolean> {
    return flowResult(
      this.project.open(root, (sessionId) =>
        configsCommands.openProject({ sessionId, isDltx, prefix, roots: createRoots([root]) })
      )
    );
  }

  /**
   * Closes the project.
   */
  @BoundAction()
  public async close(): Promise<void> {
    await flowResult(this.project.close());
  }
}
