import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { MapAnnotationsWriteOutcome } from "@xrf/ipc/types/xrf-editor-levels";
import { UnreadableLevelFile } from "@xrf/ipc/types/xrf-level-source";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { ENotificationSeverity } from "@/core/notifications/lib";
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
 * Service that holds the captured level map while its dialog shows it.
 *
 * It draws the map's annotations and writes them beside it, exports the map, and deletes, reveals and copies it.
 */
@Injectable()
export class LevelViewerCaptureResultService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Last captured map, until it is deleted, left, or the dialog closes. */
  @RefObservable()
  public captured: Nullable<ILevelCapture> = null;

  /** Annotations drawn over the map, and the SVG drawn from them as an object URL until they change. */
  @RefObservable()
  public mapAnnotations: ILevelMapAnnotations = DEFAULT_LEVEL_MAP_ANNOTATIONS;

  @RefObservable()
  public annotationsUrl: Nullable<string> = null;

  /** Settings of the map's next export. */
  @RefObservable()
  public mapExport: ILevelMapExportSettings = DEFAULT_LEVEL_MAP_EXPORT;

  /** Export of the map with the path of the last written file, cleared when another map is shown. */
  public readonly exported: CommandOperation<string> = new CommandOperation(this.log);

  /** Reports the other actions on the map: drawing its annotations, deleting, revealing and copying it. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /** Delete, reveal and copy actions on the captured map. */
  private readonly capturedFile: WrittenFileActions<ILevelCapture> = new WrittenFileActions(this.reporter, {
    nouns: { name: "capture" },
    current: () => this.captured,
    toPath: ({ image }) => image.path,
  });

  /** Reveal action on the last export. */
  private readonly exportedFile: WrittenFileActions<string> = new WrittenFileActions(this.reporter, {
    nouns: { name: "export" },
    current: () => this.exported.value,
    toPath: (path) => path,
  });

  /**
   * Last write of the annotations beside the map.
   *
   * Each write starts after the one before it, so the file on disk is the last one drawn, which an export reads.
   */
  private annotationsWritten: Promise<unknown> = Promise.resolve();

  /** Names of the unreadable level files that the user was told of for the current map. */
  private readonly toldUnreadable: Set<string> = new Set();

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly viewService: LevelViewService = inject(LevelViewService)
  ) {}

  @OnDeactivation()
  public onDeactivation(): void {
    this.show(null);
  }

  /**
   * Session of the open level, which the annotations are drawn from, or null without one.
   */
  @Computed()
  public get sessionId(): Nullable<string> {
    return this.loadService.level.value?.selected.sessionId ?? null;
  }

  /**
   * Whether the map is being exported, which prevents deleting or leaving it.
   */
  @Computed()
  public get isExporting(): boolean {
    return this.exported.isLoading;
  }

  /**
   * Shows a captured map in place of the current one.
   *
   * It drops the current map's annotations and export, and cancels an export that is still running.
   *
   * @param captured - Captured map, or null for none.
   */
  @BoundAction()
  public show(captured: Nullable<ILevelCapture>): void {
    if (this.captured) {
      URL.revokeObjectURL(this.captured.image.url);
    }

    cancelFlow(this, "exportAs");
    this.captured = captured;
    this.exported.reset();
    this.toldUnreadable.clear();
    this.showAnnotations(null);
  }

  /**
   * Clears the map and resets the export settings when the dialog opens.
   *
   * The annotations start from the view's helpers. The dialog changes them for its own maps and never changes the view.
   */
  @BoundAction()
  public reset(): void {
    this.show(null);
    this.mapExport = DEFAULT_LEVEL_MAP_EXPORT;
    this.mapAnnotations = toLevelMapAnnotationsOf(this.viewService.helpers);
  }

  /**
   * Returns from the map to the parameters and keeps its file. It does nothing during an export.
   */
  @BoundAction()
  public back(): void {
    if (!this.isExporting) {
      this.show(null);
    }
  }

  /**
   * Changes the map's annotations and draws them again.
   */
  @BoundAction()
  public setMapAnnotations(annotations: ILevelMapAnnotations): void {
    this.mapAnnotations = annotations;
    void this.drawAnnotations();
  }

  /**
   * Draws the current map's annotations and writes them beside it, then shows them if the map is still open.
   */
  @LatestFlow()
  public *drawAnnotations(): TFlow {
    const captured: Nullable<ILevelCapture> = this.captured;
    const sessionId: Nullable<string> = this.sessionId;

    if (!captured || !sessionId) {
      return;
    }

    const request = toMapAnnotationsWriteRequest(this.mapAnnotations, captured.image.path, captured.area);
    const writing: Promise<SessionSnapshot<MapAnnotationsWriteOutcome>> = this.annotationsWritten.then(() =>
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
      this.showAnnotations(URL.createObjectURL(new Blob([result.value.svg], { type: "image/svg+xml" })));
      this.tellUnreadable(result.value.unreadable);
    }
  }

  /**
   * Changes the export settings, limited to an export that the backend can write.
   *
   * @param patch - Settings to change.
   */
  @BoundAction()
  public setMapExport(patch: Partial<ILevelMapExportSettings>): void {
    this.mapExport = toLevelMapExportSettings(this.mapExport, patch);
  }

  /**
   * Exports the map with the current settings to a file chosen in a save dialog.
   */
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

  /**
   * Deletes the map permanently, with its annotations once they are written. It does nothing during an export.
   */
  @LeadingFlow()
  public *remove(): TFlow {
    if (this.isExporting) {
      return;
    }

    if (yield* this.capturedFile.remove((captured: ILevelCapture) => this.delete(captured))) {
      this.show(null);
    }
  }

  /**
   * Shows the map's file selected in its directory.
   */
  @LeadingFlow()
  public *reveal(): TFlow {
    yield* this.capturedFile.reveal();
  }

  /**
   * Shows the last export selected in its directory.
   */
  @LeadingFlow()
  public *revealExport(): TFlow {
    yield* this.exportedFile.reveal();
  }

  /**
   * Copies the map's path to the clipboard.
   */
  @LeadingFlow()
  public *copyPath(): TFlow {
    yield* this.capturedFile.copyPath();
  }

  /**
   * Copies the map's image to the clipboard.
   */
  @LeadingFlow()
  public *copyImage(): TFlow {
    yield* this.capturedFile.copyImage(({ image }) => image);
  }

  /**
   * Writes a captured map with the current export settings.
   *
   * @param captured - Captured map.
   * @param captured.image - Image of the map.
   * @param target - Path from the save dialog.
   * @returns Path of the written file.
   */
  private async writeExport({ image }: ILevelCapture, target: string): Promise<string> {
    const request = toMapExportRequest(this.mapExport, image.path, target, Math.max(image.width, image.height));

    // The export reads the annotations from disk, so the last write must finish first.
    await this.annotationsWritten;
    await levelsCommands.exportMap(request);

    return target;
  }

  /**
   * Deletes a captured map once its annotations are written.
   */
  private async delete({ image }: ILevelCapture): Promise<void> {
    await this.annotationsWritten;
    await levelsCommands.deleteScreenshot(image.path);
  }

  /**
   * Warns of the level files that do not read, whose objects the map lacks, once for each file of a map.
   */
  private tellUnreadable(unreadable: ReadonlyArray<UnreadableLevelFile>): void {
    const untold: Array<UnreadableLevelFile> = unreadable.filter(({ name }) => !this.toldUnreadable.has(name));

    if (untold.length) {
      untold.forEach(({ name }) => this.toldUnreadable.add(name));
      this.reporter.notify(ENotificationSeverity.WARNING, {
        details: untold.map(({ reason }) => reason).join("\n"),
        title: "The map lacks some annotations",
      });
    }
  }

  /**
   * Replaces the shown annotations and revokes the previous object URL.
   */
  @BoundAction()
  private showAnnotations(url: Nullable<string>): void {
    if (this.annotationsUrl) {
      URL.revokeObjectURL(this.annotationsUrl);
    }

    this.annotationsUrl = url;
  }
}
