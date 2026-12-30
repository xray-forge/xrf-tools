import { inject, Injectable } from "@wirestate/core";
import { Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { LtxSectionSchemaReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";

/**
 * Service that reads the schema judging a section, and the section's fields against it.
 */
@Injectable()
export class ConfigsSchemaService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Entry point the report belongs to, or null when there is none. */
  @Observable()
  public entry: Nullable<string> = null;

  /** Section the report describes, or null when there is none. */
  @Observable()
  public section: Nullable<string> = null;

  /**
   * Schema report of that section; its value is null when the entry point has no such section.
   */
  @Observable()
  public report: AsyncState<LtxSectionSchemaReport> = AsyncState.idle();

  public constructor(private readonly projectService: ConfigsProjectService = inject(ConfigsProjectService)) {}

  /**
   * Reads the schema report of a section, unless it is already held.
   *
   * @param entry - Engine path of the entry point the section belongs to.
   * @param section - Section name, as the index gives it.
   */
  @LatestFlow("report")
  public *read(entry: string, section: string): TFlow {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;

    if (!sessionId) {
      this.log.error("Cannot explain a section with no project open:", section);

      return;
    }

    if (this.entry === entry && this.section === section && this.report.isReady) {
      return;
    }

    const timer: Timer = new Timer();

    this.entry = entry;
    this.section = section;
    this.report = this.report.asLoading();

    try {
      const { value: report }: SessionSnapshot<Nullable<LtxSectionSchemaReport>> = yield* call(
        configsCommands.readSectionSchema({ entry, section, sessionId })
      );

      this.report = this.report.asReady(report);

      this.log.info(
        "Section schema read:",
        entry,
        section,
        report ? "found" : "absent",
        "in",
        formatDuration(timer.elapsed())
      );
    } catch (error) {
      this.log.error("Failed to explain the section:", entry, section, "after", formatDuration(timer.elapsed()), error);

      this.report = this.report.asFailed(transformError(error));
    }
  }

  /**
   * Cancels the read and clears the report.
   */
  public clear(): void {
    cancelFlow(this, "report");

    runInAction(() => {
      this.entry = null;
      this.section = null;
      this.report = this.report.asIdle(null);
    });
  }
}
