import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, comparer, Computed, reaction, RefObservable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError, XrfApplicationError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { visualsBulkRoutes } from "@xrf/ipc/commands/visuals-bulk";
import { VisualsMeasureModelRequest } from "@xrf/ipc/types/xrf-editor-visuals";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { RenderObjectCapture, RenderViewportId } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { restIconEdit, toUnfinishedIcon } from "@/core/icons/lib/icon-settings";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { toFormatFilters } from "@/core/path/file-filters";
import { askToSave } from "@/core/path/native-dialog";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { EPictureBackdrop, toPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { INativeViewportBehavior } from "@/core/render/services/native-viewport";
import {
  jsonCodec,
  StoredValue,
  textCodec,
  VISUAL_ICON_BACKDROP_STORAGE_KEY,
  VISUAL_ICON_STORAGE_KEY,
} from "@/core/storage";
import { IVisualCameraFit, toVisualCameraFit } from "@/core/visuals/lib/visual-views";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { noop } from "@/lib/callbacks/noop";
import { toVisualIconCapture } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-capture";
import { IVisualIconSettings, toVisualIconSettings } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

/**
 * Bounding sphere of a model, with the pose and hidden bones it was measured in.
 */
interface IMeasuredModel {
  stance: VisualsMeasureModelRequest;
  fit: IVisualCameraFit;
}

/**
 * Icon to draw: its picture request, with the pose and hidden bones of the model.
 */
interface IVisualIconShot {
  capture: RenderObjectCapture;
  /** Same picture without reflections and sharpness, or null when the icon uses neither. */
  unfinished: Nullable<RenderObjectCapture>;
  stance: VisualsMeasureModelRequest;
}

/**
 * Shows the open model as an inventory icon in the viewport, and draws the exact picture once an edit rests.
 *
 * The live view and the picture use the same request, so their view and light always match.
 */
@Injectable()
export class VisualIconService implements INativeViewportBehavior {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Whether the viewport shows the model as its icon. */
  @RefObservable()
  public isShown: boolean = false;

  /** Object URL of the last drawn icon, kept while the next one is drawn. This service revokes it. */
  @RefObservable()
  public icon: AsyncState<string> = AsyncState.idle();

  /** Object URL of that icon without reflections and sharpness, or null until drawn or when it uses neither. */
  @RefObservable()
  public unfinished: Nullable<string> = null;

  /** Whether the icon is shown without reflections and sharpness, for comparison. */
  @RefObservable()
  public isCompared: boolean = false;

  /** Last measured model, kept while the next one is measured so the live view does not flash the plain model. */
  @RefObservable()
  private measured: Nullable<IMeasuredModel> = null;

  private viewport: Nullable<NativeViewport> = null;
  /** Last request to the viewport. It draws one picture at a time, so the next request waits for this one to end. */
  private taking: Promise<unknown> = Promise.resolve();

  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  private readonly storedSettings: StoredValue<IVisualIconSettings> = new StoredValue(
    VISUAL_ICON_STORAGE_KEY,
    jsonCodec(toVisualIconSettings)
  );

  private readonly storedBackdrop: StoredValue<EPictureBackdrop> = new StoredValue(
    VISUAL_ICON_BACKDROP_STORAGE_KEY,
    textCodec(toPictureBackdrop)
  );

  public constructor(
    private readonly visualsService: VisualsService = inject(VisualsService),
    private readonly motionService: VisualMotionService = inject(VisualMotionService),
    private readonly viewService: VisualViewService = inject(VisualViewService),
    private readonly renderService: VisualRenderService = inject(VisualRenderService)
  ) {}

  /**
   * View, look and size of the icon, stored between runs and shared by every model.
   */
  @Computed()
  public get settings(): IVisualIconSettings {
    return this.storedSettings.value;
  }

  /**
   * Backdrop behind the live view and the picture, which is not part of the icon.
   */
  @Computed()
  public get backdrop(): EPictureBackdrop {
    return this.storedBackdrop.value;
  }

  /**
   * Icon on screen: the last drawn one, or its version without reflections and sharpness while comparing.
   */
  @Computed()
  public get shownIcon(): AsyncState<string> {
    return this.isCompared && this.unfinished ? AsyncState.ready(this.unfinished) : this.icon;
  }

  /**
   * Whether the icon can be saved, which needs the model drawn and measured in its current pose.
   */
  @Computed()
  public get canSave(): boolean {
    return this.shot !== null;
  }

  /**
   * Whether the icon view is on and the icon uses reflections or sharpness, so there is something to compare.
   */
  @Computed()
  public get canCompare(): boolean {
    return this.isShown && !comparer.structural(this.settings, toUnfinishedIcon(this.settings));
  }

  /**
   * Pose and hidden bones to measure the model in; null while the icon view is off, no model is open or a motion plays.
   */
  @Computed()
  private get stance(): Nullable<VisualsMeasureModelRequest> {
    const { hiddenBoneIndices, sessionId } = this.visualsService;

    if (!this.isShown || !sessionId || this.motionService.isPlaying) {
      return null;
    }

    return {
      frame: this.motionService.frame,
      hiddenBones: [...hiddenBoneIndices],
      motionId: this.motionService.posed.sessionId,
      sessionId,
    };
  }

  /**
   * Picture request of the icon, framed by the last measured sphere.
   */
  @Computed()
  private get capture(): Nullable<RenderObjectCapture> {
    return this.isShown && this.measured ? toVisualIconCapture(this.settings, this.measured.fit) : null;
  }

  /**
   * Same request without reflections and sharpness, or null when the icon uses neither.
   */
  @Computed()
  private get unfinishedCapture(): Nullable<RenderObjectCapture> {
    return this.canCompare && this.measured
      ? toVisualIconCapture(toUnfinishedIcon(this.settings), this.measured.fit)
      : null;
  }

  /**
   * Picture the viewport shows live.
   */
  @Computed()
  private get live(): Nullable<RenderObjectCapture> {
    return (this.isCompared ? this.unfinishedCapture : null) ?? this.capture;
  }

  /**
   * Icon to draw, or null until the model is fully drawn and measured in its current pose.
   */
  @Computed()
  private get shot(): Nullable<IVisualIconShot> {
    const { capture, measured, stance, unfinishedCapture: unfinished } = this;

    return capture && measured && stance && this.renderService.isDrawn && comparer.structural(measured.stance, stance)
      ? { capture, stance, unfinished }
      : null;
  }

  public attach(viewport: NativeViewport): Array<() => void> {
    this.viewport = viewport;

    return [
      reaction(() => this.stance, this.measure, { equals: comparer.structural, fireImmediately: true }),
      reaction(() => this.live, this.viewService.setObject, { equals: comparer.structural, fireImmediately: true }),
      reaction(() => this.backdrop, this.viewService.setObjectBackdrop, { fireImmediately: true }),
      reaction(() => this.shot, this.take, { equals: comparer.structural, fireImmediately: true }),
      () => {
        this.viewport = null;
      },
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.setShown(false);
  }

  /**
   * Switches the viewport between the icon and the explorer's own view.
   *
   * Showing the icon pauses a playing motion on its current frame.
   *
   * @param isShown - Whether to show the icon.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown;

    if (isShown) {
      this.motionService.pause();
    } else {
      // A null call cancels a run in progress, which matters when no viewport is attached to trigger one.
      void this.measure(null);
      void this.take(null);
      this.measured = null;
      this.viewService.setObject(null);
      this.setIcon(AsyncState.idle());
    }
  }

  /**
   * Stores new icon settings.
   *
   * @param settings - View, look and size of the icon.
   */
  @BoundAction()
  public setSettings(settings: IVisualIconSettings): void {
    this.storedSettings.set(settings);
  }

  /**
   * Stores a change of the icon settings.
   *
   * @param change - Settings to change; the rest are kept.
   */
  @BoundAction()
  public changeSettings(change: Partial<IVisualIconSettings>): void {
    this.setSettings({ ...this.settings, ...change });
  }

  /**
   * Stores the backdrop of the live view and the picture.
   *
   * @param backdrop - Backdrop to show.
   */
  @BoundAction()
  public setBackdrop(backdrop: EPictureBackdrop): void {
    this.storedBackdrop.set(backdrop);
  }

  /**
   * Shows the icon with or without reflections and sharpness.
   *
   * @param isCompared - Whether to leave them out.
   */
  @BoundAction()
  public setCompared(isCompared: boolean): void {
    this.isCompared = isCompared;
  }

  /**
   * Asks for a path and saves the icon there, as a DDS texture or a PNG.
   *
   * @param section - Item the icon is for, which names the file and makes DDS the first choice, or null for none.
   * @returns Whether the icon was saved.
   */
  @LeadingFlow()
  public *save(section: Nullable<string>): TFlow<boolean> {
    const shot: Nullable<IVisualIconShot> = this.shot;

    if (!shot) {
      return false;
    }

    const path: Nullable<string> = yield* call(
      askToSave({
        filters: toFormatFilters(
          section ? [EXrayExtension.DDS, EXrayExtension.PNG] : [EXrayExtension.PNG, EXrayExtension.DDS],
          (format: EXrayExtension) => (format === EXrayExtension.DDS ? "Texture" : "PNG image")
        ),
        start: section ? `${section}.${EXrayExtension.DDS}` : `icon.${EXrayExtension.PNG}`,
        title: "Save the icon",
      })
    );

    if (!path) {
      return false;
    }

    const completion: TCommandCompletion<null> = yield* this.reporter.run({
      command: () => this.ask("saveIcon", (id) => visualsCommands.saveIcon(id, shot.capture, path)),
      failure: "Could not save the icon",
      name: "Save icon",
      subject: path,
      success: () => ({ details: path, title: "Icon saved" }),
    });

    return completion.error === null;
  }

  /**
   * Measures the model in a pose. The latest call wins, and a null stance keeps the last measurement.
   */
  @LatestFlow()
  private *measure(stance: Nullable<VisualsMeasureModelRequest>): TFlow {
    if (!stance) {
      return;
    }

    try {
      const { value: sphere } = yield* call(visualsCommands.measureModel(stance));
      const fit: Nullable<IVisualCameraFit> = sphere ? toVisualCameraFit(sphere) : null;

      this.measured = fit ? { fit, stance } : null;

      if (!fit) {
        this.setIcon(AsyncState.failed(new XrfApplicationError("Nothing of this model is drawn.")));
      }
    } catch (error: unknown) {
      const failure: Error = transformError(error);

      this.log.error("Failed to measure the model:", failure);
      this.measured = null;
      this.setIcon(AsyncState.failed(failure));
    }
  }

  /**
   * Draws the icon once an edit rests. The latest call wins, and a null shot keeps the last icon on screen.
   */
  @LatestFlow()
  private *take(shot: Nullable<IVisualIconShot>): TFlow {
    if (!shot) {
      // This call cancelled the run in progress.
      if (this.icon.isLoading) {
        this.icon = this.icon.asIdle(this.icon.value);
      }

      return;
    }

    this.icon = this.icon.asLoading();

    try {
      yield* call(restIconEdit());

      const icon: Nullable<Blob> = yield* call(this.draw(shot.capture));

      if (icon) {
        this.setIcon(AsyncState.ready(URL.createObjectURL(icon)));
      }
    } catch (error: unknown) {
      const failure: Error = transformError(error);

      this.log.error("Failed to take the icon:", failure);
      this.setIcon(AsyncState.failed(failure));

      return;
    }

    if (!shot.unfinished) {
      return;
    }

    // Drawn ahead, so a comparison shows at once. The icon stays valid when this fails.
    try {
      const unfinished: Nullable<Blob> = yield* call(this.draw(shot.unfinished));

      this.unfinished = unfinished ? URL.createObjectURL(unfinished) : null;
    } catch (error: unknown) {
      this.log.warn("Failed to take the icon without its finishing effects:", transformError(error));
    }
  }

  /**
   * Draws a picture as a PNG, or returns null when no viewport is attached.
   */
  private async draw(capture: RenderObjectCapture): Promise<Nullable<Blob>> {
    const png: Nullable<ArrayBuffer> = await this.ask("captureIcon", (id) =>
      fetchBulk(visualsBulkRoutes.captureIcon(id, capture))
    );

    return png ? new Blob([png], { type: "image/png" }) : null;
  }

  /** Sends a request to the viewport after the previous one ends, or returns null when no viewport is attached. */
  private ask<T>(command: string, send: (id: RenderViewportId) => Promise<T>): Promise<Nullable<T>> {
    const asked: Promise<Nullable<T>> = this.taking.then(
      () => this.viewport?.ask<Nullable<T>>(command, send, null) ?? null
    );

    this.taking = asked.catch(noop);

    return asked;
  }

  /**
   * Replaces the icon and revokes the URLs of the previous pictures.
   */
  private setIcon(icon: AsyncState<string>): void {
    for (const url of [this.icon.value, this.unfinished]) {
      if (url && url !== icon.value) {
        URL.revokeObjectURL(url);
      }
    }

    runInAction(() => {
      this.icon = icon;
      this.unfinished = null;
    });
  }
}
