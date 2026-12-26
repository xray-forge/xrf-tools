import { formatDuration } from "@xrf/format";
import { RecordingOutcome, RecordingProgress } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";

/**
 * Dropped frames and sound blocks of a running or written recording.
 */
export type TRecordingDrops = Pick<RecordingOutcome, "droppedFrames" | "droppedSound">;

/**
 * Texts about a recording, for the status bar while it runs and for its toast and notice afterwards.
 */
export class LevelViewerRecordingReadout {
  /**
   * Describes the length and drops of a running recording.
   *
   * @param progress - Progress of the recording, or null before its first report.
   */
  public static describeProgress(progress: Nullable<RecordingProgress>): string {
    if (!progress) {
      return "Recording…";
    }

    return (
      `Recording ${LevelViewerRecordingReadout.describeLength(progress.elapsed)}, ` +
      LevelViewerRecordingReadout.describeDrops(progress)
    );
  }

  /**
   * Describes the length, size and drops of a written recording.
   */
  public static describeOutcome(outcome: RecordingOutcome): string {
    return (
      `${LevelViewerRecordingReadout.describeLength(outcome.duration)} · ${outcome.width} × ${outcome.height} · ` +
      LevelViewerRecordingReadout.describeDrops(outcome)
    );
  }

  /**
   * Describes the dropped frames and sound blocks, or notes that none were dropped.
   */
  public static describeDrops(drops: TRecordingDrops): string {
    if (!LevelViewerRecordingReadout.hasDrops(drops)) {
      return "nothing dropped";
    }

    return `${drops.droppedFrames} frames and ${drops.droppedSound} sound blocks dropped`;
  }

  public static hasDrops(drops: TRecordingDrops): boolean {
    return drops.droppedFrames + drops.droppedSound > 0;
  }

  /**
   * Returns the file name of a recording's path.
   */
  public static getFileName(file: string): string {
    return file.split(/[\\/]/).at(-1) ?? file;
  }

  /**
   * Formats a recording's length as a duration, zero while unknown.
   */
  private static describeLength(seconds: Nullable<number>): string {
    return formatDuration((seconds ?? 0) * 1000);
  }
}
