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

import { ICON_EDIT_REST, toUnfinishedIcon } from "@/core/icons/lib/icon-settings";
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
import { toVisualIconCapture } from "@/tools/visuals-explorer/lib/icon/visual-icon-capture";
import { IVisualIconSettings, toVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";

/** The sphere a model was measured within, and how it stood. */
interface IMeasuredModel {
  stance: VisualsMeasureModelRequest;
  fit: IVisualCameraFit;
}

/** What an icon is taken of: the picture asked for, and how the model stands for it. */
interface IVisualIconShot {
  capture: RenderObjectCapture;
  /** The same picture without its finishing effects; null where it has none. */
  unfinished: Nullable<RenderObjectCapture>;
  stance: VisualsMeasureModelRequest;
}

/**
 * The open model as an inventory icon: shown live in the viewport while the icon view is on, and taken as the exact
 * picture once an edit rests. The live view and the picture are one request, so they cannot disagree about how it is
 * turned or lit.
 */
@Injectable()
export class VisualIconService implements INativeViewportBehavior {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Whether the viewport shows the model as its icon. */
  @RefObservable()
  public isShown: boolean = false;

  /** An object URL of the icon last taken, kept while the next one is; this service's to let go. */
  @RefObservable()
  public icon: AsyncState<string> = AsyncState.idle();

  /** An object URL of that icon without its finishing effects, once taken; null where it has none. */
  @RefObservable()
  public unfinished: Nullable<string> = null;

  /** Whether the icon is shown without its finishing effects, to judge them by. */
  @RefObservable()
  public isCompared: boolean = false;

  /** The model last measured, kept while the next is, so the live view never drops back to the plain one between. */
  @RefObservable()
  private measured: Nullable<IMeasuredModel> = null;

  private viewport: Nullable<NativeViewport> = null;
  /** The last capture asked for: a viewport takes one at a time, so the next waits for it however it ends. */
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

  /** How the icon is turned, lit and sized: kept over runs, and from one model to the next. */
  @Computed()
  public get settings(): IVisualIconSettings {
    return this.storedSettings.value;
  }

  /** What the live view and the picture are judged against, which is no part of the icon. */
  @Computed()
  public get backdrop(): EPictureBackdrop {
    return this.storedBackdrop.value;
  }

  /** The icon on screen: without its finishing effects while they are judged, else as last taken. */
  @Computed()
  public get shownIcon(): AsyncState<string> {
    return this.isCompared && this.unfinished ? AsyncState.ready(this.unfinished) : this.icon;
  }

  /** Whether the icon on screen can be saved: the model is drawn and measured as it stands. */
  @Computed()
  public get canSave(): boolean {
    return this.shot !== null;
  }

  /** Whether the icon has finishing effects to be shown without. */
  @Computed()
  public get canCompare(): boolean {
    return this.isShown && !comparer.structural(this.settings, toUnfinishedIcon(this.settings));
  }

  /** How the model stands for its icon; null with the icon view off, no model open, or its motion playing. */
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

  /** The icon's picture, by the sphere measured last. */
  @Computed()
  private get capture(): Nullable<RenderObjectCapture> {
    return this.isShown && this.measured ? toVisualIconCapture(this.settings, this.measured.fit) : null;
  }

  /** That picture without its finishing effects; null where it has none. */
  @Computed()
  private get unfinishedCapture(): Nullable<RenderObjectCapture> {
    return this.canCompare && this.measured
      ? toVisualIconCapture(toUnfinishedIcon(this.settings), this.measured.fit)
      : null;
  }

  /** What the viewport shows live. */
  @Computed()
  private get live(): Nullable<RenderObjectCapture> {
    return (this.isCompared ? this.unfinishedCapture : null) ?? this.capture;
  }

  /** The icon to take; null until the model is drawn whole and measured as it stands. */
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
   * Shows the model as its icon, or as the explorer's own view again. An icon is a still, so a motion playing stops on
   * its frame.
   *
   * @param isShown - Whether to show the icon.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown;

    if (isShown) {
      this.motionService.pause();
    } else {
      // Nothing to measure or take cancels what is under way, with no viewport attached to ask for it.
      void this.measure(null);
      void this.take(null);
      this.measured = null;
      this.viewService.setObject(null);
      this.setIcon(AsyncState.idle());
    }
  }

  /**
   * @param settings - How the icon is turned, lit and sized from now on.
   */
  @BoundAction()
  public setSettings(settings: IVisualIconSettings): void {
    this.storedSettings.set(settings);
  }

  /**
   * @param change - What changes of how the icon is drawn, the rest staying as it is.
   */
  @BoundAction()
  public changeSettings(change: Partial<IVisualIconSettings>): void {
    this.setSettings({ ...this.settings, ...change });
  }

  /**
   * @param backdrop - What the live view and the picture are judged against from now on.
   */
  @BoundAction()
  public setBackdrop(backdrop: EPictureBackdrop): void {
    this.storedBackdrop.set(backdrop);
  }

  /**
   * @param isCompared - Whether to show the icon without its finishing effects.
   */
  @BoundAction()
  public setCompared(isCompared: boolean): void {
    this.isCompared = isCompared;
  }

  /**
   * Asks where to keep the icon on screen, and writes it there: as the texture an item's icon is read from, or a PNG.
   *
   * @param section - Item it is the icon of, which names its texture, or none.
   * @returns Whether it was written.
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

  /** Measures the model as it stands, latest wins; a stance of none leaves the last measured. */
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

  /** Takes the icon once its edit rests, latest wins; none to take leaves the last one on screen. */
  @LatestFlow()
  private *take(shot: Nullable<IVisualIconShot>): TFlow {
    if (!shot) {
      // The one under way was cancelled by this call.
      if (this.icon.isLoading) {
        this.icon = this.icon.asIdle(this.icon.value);
      }

      return;
    }

    this.icon = this.icon.asLoading();

    try {
      yield* call(new Promise<void>((resolve) => setTimeout(resolve, ICON_EDIT_REST)));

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

    // Taken ahead, so a comparison shows it at once. The icon stands without it.
    try {
      const unfinished: Nullable<Blob> = yield* call(this.draw(shot.unfinished));

      this.unfinished = unfinished ? URL.createObjectURL(unfinished) : null;
    } catch (error: unknown) {
      this.log.warn("Failed to take the icon without its finishing effects:", transformError(error));
    }
  }

  /** The picture as a PNG; null with no viewport attached. */
  private async draw(capture: RenderObjectCapture): Promise<Nullable<Blob>> {
    const png: Nullable<ArrayBuffer> = await this.ask("captureIcon", (id) =>
      fetchBulk(visualsBulkRoutes.captureIcon(id, capture))
    );

    return png ? new Blob([png], { type: "image/png" }) : null;
  }

  /** Asks the viewport for one capture once the one before it ended; null with no viewport attached. */
  private ask<T>(command: string, send: (id: RenderViewportId) => Promise<T>): Promise<Nullable<T>> {
    const asked: Promise<Nullable<T>> = this.taking.then(
      () => this.viewport?.ask<Nullable<T>>(command, send, null) ?? null
    );

    this.taking = asked.catch(noop);

    return asked;
  }

  /** Shows an icon in place of the last, whose pictures are let go. */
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
