import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { CommandReporter } from "@/core/operations/lib/command-reporter";
import { noop } from "@/lib/callbacks/noop";
import { askLevelCaptureExportTarget } from "@/tools/level-viewer/lib/capture/level-capture-export-target";
import { ILevelCapture } from "@/tools/level-viewer/lib/capture/level-captured";
import { toLevelViewerFileName, toLevelViewerLevelName } from "@/tools/level-viewer/lib/files/level-viewer-file-stem";
import { WrittenFileActions } from "@/tools/level-viewer/lib/files/written-file-actions";
import {
  DEFAULT_LEVEL_MAP_ANNOTATIONS,
  ILevelMapAnnotations,
  toLevelMapAnnotationsOf,
  toMapAnnotationsWriteRequest,
} from "@/tools/level-viewer/lib/map/level-map-annotations";
import {
  DEFAULT_LEVEL_MAP_EXPORT,
  ILevelMapExportSettings,
  toLevelMapExportSettings,
  toMapExportRequest,
} from "@/tools/level-viewer/lib/map/level-map-export";

/**
 * What the level viewer's capture wrote, while its dialog shows it: the map, the annotations drawn over it and written
 * beside it, how it is exported and where it last was, and deleting, revealing and copying it.
 */
@Injectable()
export class LevelViewerCaptureResultService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** What was last captured, until it is deleted, left or the dialog closes. */
  @RefObservable()
  public captured: Nullable<ILevelCapture> = null;

  /** What of a map's annotations is drawn over it, and the SVG drawn of them, as an object URL, until it changes. */
  @RefObservable()
  public mapAnnotations: ILevelMapAnnotations = DEFAULT_LEVEL_MAP_ANNOTATIONS;

  @RefObservable()
  public annotationsUrl: Nullable<string> = null;

  /** How the map's next export is written. */
  @RefObservable()
  public mapExport: ILevelMapExportSettings = DEFAULT_LEVEL_MAP_EXPORT;

  /** The capture's export: where the last was written, until another capture is shown. */
  public readonly exported: CommandOperation<string> = new CommandOperation(this.log);

  /** Reports what else is done with the capture: its annotations drawn, deleting, showing and copying it. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /** Deletes, shows and copies what was captured. */
  private readonly capturedFile: WrittenFileActions<ILevelCapture> = new WrittenFileActions(this.reporter, {
    nouns: { name: "capture" },
    current: () => this.captured,
    toPath: ({ image }) => image.path,
  });

  /** Shows the last export. */
  private readonly exportedFile: WrittenFileActions<string> = new WrittenFileActions(this.reporter, {
    nouns: { name: "export" },
    current: () => this.exported.value,
    toPath: (path) => path,
  });

  /**
   * The last of the annotations' writes beside the map, each sent once the one before it ended, so the file on disk is
   * the last drawn, which an export reads.
   */
  private annotationsWritten: Promise<unknown> = Promise.resolve();

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly viewService: LevelViewService = inject(LevelViewService)
  ) {}

  @OnDeactivation()
  public onDeactivation(): void {
    this.show(null);
  }

  /** The backend's opening of the level, which its annotations are drawn from, or null for none. */
  @Computed()
  public get sessionId(): Nullable<string> {
    return this.loadService.level.value?.selected.sessionId ?? null;
  }

  /** Whether the capture is being exported, during which it is neither deleted nor left. */
  @Computed()
  public get isExporting(): boolean {
    return this.exported.isLoading;
  }

  /**
   * Shows `captured`, or nothing, letting what it replaces go with the export written of it: an export still running
   * lands on no other capture.
   *
   * @param captured - What was captured, or null for nothing.
   */
  @BoundAction()
  public show(captured: Nullable<ILevelCapture>): void {
    if (this.captured) {
      URL.revokeObjectURL(this.captured.image.url);
    }

    cancelFlow(this, "exportAs");
    this.captured = captured;
    this.exported.reset();
    this.showAnnotations(null);
  }

  /**
   * Shows nothing and puts every export setting back, for a dialog opened afresh, its annotations on the view's helper
   * choices: the dialog overrides them for its own maps and changes nothing of the view's.
   */
  @BoundAction()
  public reset(): void {
    this.show(null);
    this.mapExport = DEFAULT_LEVEL_MAP_EXPORT;
    this.mapAnnotations = toLevelMapAnnotationsOf(this.viewService.helpers);
  }

  /** Goes back to the parameters from what was captured, which stays in its directory; nothing while it is exported. */
  @BoundAction()
  public back(): void {
    if (!this.isExporting) {
      this.show(null);
    }
  }

  /**
   * @param annotations - What of a map's annotations is drawn from now on, which draws them again.
   */
  @BoundAction()
  public setMapAnnotations(annotations: ILevelMapAnnotations): void {
    this.mapAnnotations = annotations;
    void this.drawAnnotations();
  }

  /** Draws the annotations asked for over the map shown and writes them beside it, then shows them while it is. */
  @LatestFlow()
  public *drawAnnotations(): TFlow {
    const captured: Nullable<ILevelCapture> = this.captured;
    const sessionId: Nullable<string> = this.sessionId;

    if (!captured || !sessionId) {
      return;
    }

    const request = toMapAnnotationsWriteRequest(this.mapAnnotations, captured.image.path, captured.area);
    const writing: Promise<SessionSnapshot<string>> = this.annotationsWritten.then(() =>
      levelsCommands.writeMapAnnotations(sessionId, request)
    );

    this.annotationsWritten = writing.catch(noop);

    const { result } = yield* this.reporter.run({
      name: "Draw map annotations",
      subject: captured.image.path,
      command: () => writing,
      failure: "Could not draw the map's annotations",
    });

    if (result && this.captured === captured) {
      this.showAnnotations(URL.createObjectURL(new Blob([result.value], { type: "image/svg+xml" })));
    }
  }

  /**
   * @param patch - What of the map's export changes, kept to an export the backend writes.
   */
  @BoundAction()
  public setMapExport(patch: Partial<ILevelMapExportSettings>): void {
    this.mapExport = toLevelMapExportSettings(this.mapExport, patch);
  }

  /** Writes the map again as its export settings ask, to the file a save dialog answers. */
  @LeadingFlow()
  public *exportAs(): TFlow {
    const captured: Nullable<ILevelCapture> = this.captured;

    if (!captured) {
      return;
    }

    const level: Nullable<string> = toLevelViewerLevelName(this.loadService.level.value?.selected.value.source);
    const { result: target } = yield* this.reporter.run({
      name: "Choose where to export the level map",
      command: () => askLevelCaptureExportTarget(toLevelViewerFileName(level), this.mapExport.kind),
      failure: "Could not export the level map",
    });

    if (!target || this.captured !== captured) {
      return;
    }

    yield* this.exported.run({
      name: "Export level map",
      subject: target,
      command: () => this.writeExport(captured, target),
      failure: "Could not export the level map",
    });
  }

  /** Deletes what was captured for good, with its annotations once they are written; nothing while it is exported. */
  @LeadingFlow()
  public *remove(): TFlow {
    if (this.isExporting) {
      return;
    }

    if (yield* this.capturedFile.remove((captured: ILevelCapture) => this.delete(captured))) {
      this.show(null);
    }
  }

  /** Shows what was captured selected in its directory. */
  @LeadingFlow()
  public *reveal(): TFlow {
    yield* this.capturedFile.reveal();
  }

  /** Shows the last export selected in its directory. */
  @LeadingFlow()
  public *revealExport(): TFlow {
    yield* this.exportedFile.reveal();
  }

  /** Puts the capture's path on the clipboard. */
  @LeadingFlow()
  public *copyPath(): TFlow {
    yield* this.capturedFile.copyPath();
  }

  /** Puts the capture's image on the clipboard. */
  @LeadingFlow()
  public *copyImage(): TFlow {
    yield* this.capturedFile.copyImage(({ image }) => image);
  }

  /**
   * Writes a captured map again as its export settings ask.
   *
   * @param captured - The map captured.
   * @param captured.image - Its picture, as the dialog shows it.
   * @param target - The file the save dialog answered.
   * @returns The file it was written to.
   */
  private async writeExport({ image }: ILevelCapture, target: string): Promise<string> {
    const request = toMapExportRequest(this.mapExport, image.path, target, Math.max(image.width, image.height));

    // The annotations drawn last are on disk before the export reads them.
    await this.annotationsWritten;
    await levelsCommands.exportMap(request);

    return target;
  }

  /** Deletes `captured` once the annotations drawn over it are written. */
  private async delete({ image }: ILevelCapture): Promise<void> {
    await this.annotationsWritten;
    await levelsCommands.deleteScreenshot(image.path);
  }

  /** Shows the annotations drawn at `url`, or none, letting the ones they replace go. */
  @BoundAction()
  private showAnnotations(url: Nullable<string>): void {
    if (this.annotationsUrl) {
      URL.revokeObjectURL(this.annotationsUrl);
    }

    this.annotationsUrl = url;
  }
}
