import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { TFlow } from "@xrf/flow";
import { assetsCommands } from "@xrf/ipc/commands/assets";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EXrayAssetType, XrayAsset, XrayRoot, XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { createRoots, describeRoots } from "@/core/assets/lib/roots";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/**
 * Browses a set of roots and lists every visual in them.
 */
@Injectable()
export class VisualsBrowseService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Browsed roots, empty when a single model was opened directly. */
  public readonly roots: SessionRootResource<XrayRoots> = new SessionRootResource(this.log, {
    subject: "visual roots",
    close: visualsCommands.closeBrowse,
    restore: visualsCommands.restoreBrowse,
    adopted: (snapshot: SessionSnapshot<XrayRoots>) => this.list(snapshot.value),
  });

  /** Visuals of the browsed roots, listed again each time roots are opened or restored. */
  public readonly visuals: CommandOperation<Array<XrayAsset>> = new CommandOperation(this.log);

  /**
   * Whether any roots are browsed, which shows the tree panel.
   */
  @Computed()
  public get isBrowsing(): boolean {
    return this.roots.value !== null;
  }

  /**
   * Browsed roots on one line, or null when none are browsed.
   */
  @Computed()
  public get rootsLabel(): Nullable<string> {
    return this.roots.value ? describeRoots(this.roots.value) : null;
  }

  /**
   * Paths of the browsed roots, in search order; empty when none are browsed.
   */
  @Computed()
  public get rootPaths(): Array<string> {
    return this.roots.value?.roots.map((root: XrayRoot) => root.path) ?? [];
  }

  /**
   * Restores the roots the backend is still browsing.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.roots.restore());
  }

  /**
   * Browses a root and lists every visual in it.
   *
   * @param root - Filesystem path of the directory or installation.
   * @param assetRoot - Extra tree searched after it, or null for none.
   * @returns Whether the root opened, even when listing its visuals then failed.
   */
  @BoundAction()
  public open(root: string, assetRoot: Nullable<string> = null): Promise<boolean> {
    // The backend keeps both paths, so a reload restores the pair and later reads search the same roots.
    const roots: XrayRoots = createRoots([root, assetRoot]);

    return flowResult(this.roots.open(describeRoots(roots), visualsCommands.openBrowse, roots));
  }

  /**
   * Stops browsing, keeping the open model on screen.
   */
  @BoundAction()
  public async close(): Promise<void> {
    if (await flowResult(this.roots.close())) {
      this.visuals.reset();
    }
  }

  /**
   * Lists the visuals of the roots, clearing the old list first so a failure never shows visuals of other roots.
   *
   * @param roots - Roots the backend opened.
   */
  private *list(roots: XrayRoots): TFlow {
    this.visuals.reset();

    yield* this.visuals.run({
      name: "List visuals",
      subject: describeRoots(roots),
      command: () => assetsCommands.listAssets(roots, EXrayAssetType.OGF),
      failure: "Could not list the visuals",
    });
  }
}
