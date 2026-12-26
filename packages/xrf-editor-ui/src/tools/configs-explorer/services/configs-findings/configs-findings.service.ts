import { inject, Injectable } from "@wirestate/core";
import { Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { LtxAnchoredFinding } from "@xrf/ipc/types/xrf-ltx-inspect";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { toOrderedFindings } from "@/core/ltx/lib/findings";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";

/**
 * Service that verifies one entry point and holds its findings.
 */
@Injectable()
export class ConfigsFindingsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Entry point the findings belong to, or null when none was verified. */
  @Observable()
  public entry: Nullable<string> = null;

  /** Findings of that entry point, sorted by config, then by line. */
  @Observable()
  public findings: AsyncState<Array<LtxAnchoredFinding>> = AsyncState.idle([]);

  public constructor(private readonly projectService: ConfigsProjectService = inject(ConfigsProjectService)) {}

  /**
   * Verifies an entry point, unless its findings are already held.
   *
   * @param entry - Engine path of the entry point.
   */
  @LatestFlow("findings")
  public *open(entry: string): TFlow {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;

    if (!sessionId) {
      this.log.error("Cannot verify an entry point with no project open:", entry);

      return;
    }

    if (this.entry === entry && this.findings.isReady) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Verifying config entry point:", entry);
    this.entry = entry;
    this.findings = this.findings.asLoading();

    try {
      const { value: found }: SessionSnapshot<Array<LtxAnchoredFinding>> = yield* call(
        configsCommands.listFindings({ entry, sessionId })
      );

      this.log.info("Verified", entry, "with", found.length, "finding(s), in", formatDuration(timer.elapsed()));

      this.findings = this.findings.asReady(toOrderedFindings(found));
    } catch (error) {
      this.log.error("Failed to verify the entry point:", entry, "after", formatDuration(timer.elapsed()), error);

      this.findings = this.findings.asFailed(transformError(error));
    }
  }

  /**
   * Cancels the verification and drops the findings.
   */
  public clear(): void {
    cancelFlow(this, "findings");

    runInAction(() => {
      this.entry = null;
      this.findings = this.findings.asIdle([]);
    });
  }
}
