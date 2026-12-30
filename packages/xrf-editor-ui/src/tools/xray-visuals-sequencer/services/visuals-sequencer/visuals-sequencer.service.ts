import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { IVisualPose } from "@/core/visuals/lib/render";
import { VisualInspectionService } from "@/core/visuals/services/visual-inspection";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualSequenceService } from "@/tools/xray-visuals-sequencer/services/visual-sequence";

/**
 * Opens the visual a sequence is built for and lists its motions.
 */
@Injectable()
export class VisualsSequencerService extends VisualInspectionService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Names of the motions the open visual can play. */
  public readonly motions: CommandOperation<Array<string>> = new CommandOperation(this.log);

  /**
   * Pose of the model, taken from the playing clip of the track.
   */
  @Computed()
  public get pose(): IVisualPose {
    return { frame: this.sequenceService.frame, motion: this.sequenceService.motion };
  }

  /**
   * Always null, since the sequencer neither highlights nor hides bones.
   */
  public get boneControls(): null {
    return null;
  }

  public constructor(
    loadService: VisualLoadService = inject(VisualLoadService),
    private readonly sequenceService: VisualSequenceService = inject(VisualSequenceService)
  ) {
    super(loadService);
  }

  /**
   * Restores the visual the backend still has selected and lists its motions.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await this.loadService.restore();
    await flowResult(this.list());
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.sequenceService.clear();
  }

  /**
   * Opens a loose visual from disk and lists its motions.
   *
   * @param path - Filesystem path of the `.ogf` file.
   * @param assetRoot - Extra tree searched for its references, or null to search only the file's own.
   */
  @BoundAction()
  public async openFile(path: string, assetRoot: Nullable<string> = null): Promise<void> {
    // The file's own tree is searched first for textures and animation files, then the extra one.
    await this.open({ kind: EAssetSource.FILE, path }, path, assetRoot);
  }

  /**
   * Closes the open visual, on screen and in the backend.
   */
  @BoundAction()
  public async close(): Promise<void> {
    this.forgetMotions();

    await this.loadService.close();
  }

  /**
   * Opens a visual and lists its motions.
   *
   * @param source - Source of the visual.
   * @param asset - File whose own tree is searched first, or null for none.
   * @param assetRoot - Extra tree searched after it, or null for none.
   */
  private async open(
    source: AssetSource,
    asset: Nullable<string> = null,
    assetRoot: Nullable<string> = null
  ): Promise<void> {
    this.forgetMotions();

    if (await this.loadService.open(source, await this.getRoots(asset, assetRoot))) {
      await flowResult(this.list());
    }
  }

  /**
   * Drops the listed motions and the track built from them.
   */
  @BoundAction()
  private forgetMotions(): void {
    // A track names motions of the model it was built for, and another one is about to open.
    this.sequenceService.clear();
    cancelFlow(this, "motions");
    this.motions.reset();
  }

  /**
   * Lists the motions of the open visual. A newer listing replaces one still running.
   */
  @LatestFlow("motions")
  private *list(): TFlow {
    const sessionId: Nullable<string> = this.sessionId;

    if (!this.hasMotions || !sessionId) {
      return;
    }

    yield* this.motions.run({
      name: "List sequencer motions",
      subject: sessionId,
      command: () => visualsCommands.listMotions(sessionId).then((listed) => listed.value),
      failure: "Could not list the motions",
    });
  }

  /**
   * Returns the roots a visual's references are searched in: the asset's own tree, then the extra one.
   *
   * @param asset - File whose own tree is searched first, or null for none.
   * @param assetRoot - Extra tree searched after it, or null for none.
   */
  private async getRoots(asset: Nullable<string> = null, assetRoot: Nullable<string> = null): Promise<XrayRoots> {
    return createRoots([assetRoot], asset);
  }
}
