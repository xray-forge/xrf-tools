import { Channel } from "@tauri-apps/api/core";
import { inject, Injectable } from "@wirestate/core";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { RecordingProgress } from "@xrf/ipc/types/xrf-editor-levels";
import { CaptureOutcome } from "@xrf/ipc/types/xrf-editor-render";
import { LevelMapRequest } from "@xrf/ipc/types/xrf-level-map-renderer";
import { RenderViewportId } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { ILevelRenderJob } from "@/core/level/lib/render/level-render-job";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior } from "@/core/render/services/native-viewport";

/**
 * Service that writes the level viewport to files: screenshots, level maps and recordings with sound.
 */
@Injectable()
export class LevelCapturesService implements INativeViewportBehavior {
  private viewport: Nullable<NativeViewport> = null;

  /**
   * @param viewService - Source of the helper options for screenshots.
   */
  public constructor(private readonly viewService: LevelViewService = inject(LevelViewService)) {}

  /**
   * Writes the viewport's next finished frame to a PNG file, without overlays.
   *
   * Helpers are included while they are shown and enabled for screenshots.
   *
   * @param path - Path of the PNG file.
   * @returns Whether it was written, false without an attached viewport; rejects when the screenshot fails.
   */
  public async saveScreenshot(path: string): Promise<boolean> {
    const viewport: Nullable<NativeViewport> = this.viewport;
    const { isShown, isScreenshotHelped } = this.viewService.helpers;

    return viewport
      ? viewport.ask(
          "saveScreenshot",
          async (id: RenderViewportId) => {
            await levelsCommands.saveScreenshot({
              path,
              screenshot: { isHelped: isShown && isScreenshotHelped },
              viewport: id,
            });

            return true;
          },
          false
        )
      : false;
  }

  /**
   * Captures a level map to a PNG file.
   *
   * @param map - Level map to capture.
   * @param path - Path of the PNG file.
   * @param job - Job id and progress channel of the capture.
   * @returns The outcome, or null without an attached viewport; rejects when the capture fails.
   */
  public async captureMap(map: LevelMapRequest, path: string, job: ILevelRenderJob): Promise<Nullable<CaptureOutcome>> {
    const viewport: Nullable<NativeViewport> = this.viewport;

    return viewport
      ? viewport.ask<Nullable<CaptureOutcome>>(
          "captureMap",
          (id: RenderViewportId) => levelsCommands.captureMap({ viewport: id, map, path }, job.id, job.progress),
          null
        )
      : null;
  }

  /**
   * Starts recording the viewport.
   *
   * @param name - File name in the recordings directory, without an extension.
   * @param progress - Channel for the progress, and for the reason when the recording ends by itself.
   * @returns Path of the recording, or null without an attached viewport; rejects when it cannot start.
   */
  public async startRecording(name: string, progress: Channel<RecordingProgress>): Promise<Nullable<string>> {
    const viewport: Nullable<NativeViewport> = this.viewport;

    return viewport
      ? viewport.ask<Nullable<string>>(
          "startRecording",
          (id: RenderViewportId) => levelsCommands.startRecording(id, name, progress),
          null
        )
      : null;
  }

  public attach(viewport: NativeViewport): Array<() => void> {
    this.viewport = viewport;

    return [() => this.release()];
  }

  private release(): void {
    this.viewport = null;
  }
}
