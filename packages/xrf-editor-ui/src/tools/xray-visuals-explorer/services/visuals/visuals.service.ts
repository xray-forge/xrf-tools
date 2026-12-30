import { inject, Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { EMPTY_SET } from "@xrf/collections";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { SelectedObjectDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { Logger } from "@xrf/logging";
import { findLastSeparator } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { IVisualBoneControls } from "@/core/visuals/components/panels/visual-inspection";
import { IVisualPose } from "@/core/visuals/lib/render";
import { selectAddonBones, selectHiddenBoneIndices } from "@/core/visuals/lib/visual-bones";
import { VisualInspectionService } from "@/core/visuals/services/visual-inspection";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";

/**
 * Request to open a visual, kept so a retry can repeat it.
 */
interface IVisualOpenAttempt {
  source: AssetSource;
  roots: Array<Nullable<string>>;
  asset: Nullable<string>;
  hiddenBones: ReadonlySet<string>;
}

/**
 * Opens the explorer's visual, and highlights and hides its bones.
 */
@Injectable()
export class VisualsService extends VisualInspectionService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Name of the bone highlighted in the viewport, or null.
   */
  @Observable()
  public highlightedBone: Nullable<string> = null;

  /**
   * Names of the bones the viewport hides.
   */
  @Observable()
  public hiddenBones: ReadonlySet<string> = EMPTY_SET;

  /**
   * Pose of the model, taken from the motion that the motions panel plays.
   */
  @Computed()
  public get pose(): IVisualPose {
    return { frame: this.motionService.frame, motion: this.motionService.posed.value?.name ?? null };
  }

  /**
   * Position of the highlighted bone, or null when none is highlighted or the open model has no placed bone of that
   * name.
   */
  @Computed()
  public get highlightedJoint(): Nullable<[number, number, number]> {
    const bone: Optional<VisualBone> = this.bones.find((it: VisualBone) => it.name === this.highlightedBone);
    const position: Nullable<Vector3d> = bone?.bindTransform?.c ?? null;

    if (position === null || position.x === null || position.y === null || position.z === null) {
      return null;
    }

    return [position.x, position.y, position.z];
  }

  /**
   * Indices of the hidden bones, including their descendants.
   */
  @Computed()
  public get hiddenBoneIndices(): ReadonlySet<number> {
    return selectHiddenBoneIndices(this.bones, this.hiddenBones);
  }

  /**
   * Names of the open model's weapon addon bones, each with its own switch.
   */
  @Computed()
  public get addonBones(): Array<string> {
    return selectAddonBones(this.bones);
  }

  /**
   * Bone controls of the panels, which this service implements itself.
   */
  public get boneControls(): IVisualBoneControls {
    return this;
  }

  /**
   * Directory of the open model's file, or null when it was not opened from a file.
   */
  @Computed()
  public get containingRoot(): Nullable<string> {
    const source: Nullable<AssetSource> = this.selected?.source ?? null;

    if (source?.kind !== EAssetSource.FILE) {
      return null;
    }

    const separatorAt: number = findLastSeparator(source.path);

    return separatorAt > 0 ? source.path.slice(0, separatorAt) : null;
  }

  /**
   * Source data of the open SDK object, or null for a compiled model.
   */
  @Computed()
  public get object(): Nullable<SelectedObjectDescription> {
    return this.selected?.object ?? null;
  }

  /**
   * Last open request, which a retry repeats, or null before the first one.
   *
   * It is not observable, since nothing renders it.
   */
  private attempt: Nullable<IVisualOpenAttempt> = null;

  public constructor(
    loadService: VisualLoadService = inject(VisualLoadService),
    private readonly motionService: VisualMotionService = inject(VisualMotionService)
  ) {
    super(loadService);
  }

  /**
   * Restores the visual the backend still has selected.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await this.loadService.restore();
  }

  /**
   * Highlights a bone in the viewport.
   *
   * @param name - Name of the bone, or null to clear the highlight.
   */
  @BoundAction()
  public highlightBone(name: Nullable<string>): void {
    this.highlightedBone = name;
  }

  /**
   * Hides a bone in the viewport, or shows it again.
   *
   * @param name - Name of the bone.
   */
  @BoundAction()
  public toggleBoneVisibility(name: string): void {
    const hidden: Set<string> = new Set(this.hiddenBones);

    if (!hidden.delete(name)) {
      hidden.add(name);
    }

    this.hiddenBones = hidden;
  }

  /**
   * Shows every hidden bone again.
   */
  @BoundAction()
  public showAllBones(): void {
    this.hiddenBones = EMPTY_SET;
  }

  /**
   * Hides the given bones and shows every other one.
   *
   * @param names - Names of the bones to hide; a name the model does not have is ignored.
   */
  @BoundAction()
  public setHiddenBones(names: ReadonlySet<string>): void {
    this.hiddenBones = names;
  }

  /**
   * Opens a loose visual from disk. An SDK object is compiled as it opens.
   *
   * @param path - Filesystem path of the `.ogf` or `.object` file.
   * @param assetRoot - Extra tree searched for its references, or null to search only the file's own.
   */
  @BoundAction()
  public async openFile(path: string, assetRoot: Nullable<string> = null): Promise<void> {
    // The file's own tree is searched first, then the extra one. The textures are read from the same roots later, since
    // the description keeps them.
    await this.open({ kind: EAssetSource.FILE, path }, [assetRoot], path);
  }

  /**
   * Opens a visual of the browsed roots, loose or archived.
   *
   * @param logicalPath - Logical path of the visual, as the listing reported it.
   * @param roots - Roots to search, highest priority first.
   * @param hiddenBones - Names of the bones hidden from the start; none by default.
   */
  @BoundAction()
  public async openAsset(
    logicalPath: string,
    roots: Array<Nullable<string>>,
    hiddenBones?: ReadonlySet<string>
  ): Promise<void> {
    await this.open({ kind: EAssetSource.ASSET, logicalPath }, roots, null, hiddenBones);
  }

  /**
   * Repeats the last open request, or does nothing when there is none.
   */
  @BoundAction()
  public async retry(): Promise<void> {
    const attempt: Nullable<IVisualOpenAttempt> = this.attempt;

    if (attempt) {
      await this.open(attempt.source, attempt.roots, attempt.asset, attempt.hiddenBones);
    }
  }

  /**
   * Closes the open visual, on screen and in the backend.
   */
  @BoundAction()
  public async close(): Promise<void> {
    this.motionService.clear();

    await this.loadService.close();
  }

  /**
   * Opens a visual, with its bones shown except the given ones.
   *
   * @param source - Source of the visual.
   * @param roots - Roots to search, highest priority first.
   * @param asset - File whose own tree is searched before them, or null for none.
   * @param hiddenBones - Names of the bones hidden from the start.
   */
  private async open(
    source: AssetSource,
    roots: Array<Nullable<string>> = [],
    asset: Nullable<string> = null,
    hiddenBones: ReadonlySet<string> = EMPTY_SET
  ): Promise<void> {
    // Stored before the read, so a retry works even when the read never returns.
    this.attempt = { asset, hiddenBones, roots, source };
    this.hiddenBones = hiddenBones;

    // A motion was baked for the skeleton of the previous model.
    this.motionService.clear();

    // Only the given roots are searched; those of a browsed session already include its extra root.
    await this.loadService.open(source, createRoots(roots, asset));
  }
}
