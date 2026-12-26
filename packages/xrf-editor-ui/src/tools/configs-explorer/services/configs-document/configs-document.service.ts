import { inject, Injectable } from "@wirestate/core";
import { Computed, Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { ConfigsDocument } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxStructureParseError } from "@xrf/ipc/types/xrf-ltx-inspect";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { TConfigsReveal } from "@/tools/configs-explorer/lib/reveal";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";
import { ConfigsSchemeService } from "@/tools/configs-explorer/services/configs-scheme";

/**
 * View that shows the selected config.
 */
export enum EConfigsDocumentMode {
  /** File as written. */
  AUTHORED = "authored",
  /** Resolved content of its entry point, as the engine loads it. */
  RESOLVED = "resolved",
}

/**
 * Service that holds the selected config and its content as the backend read it.
 *
 * Reads carry the project's session id, so the backend refuses one made for a project that has closed.
 */
@Injectable()
export class ConfigsDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Engine path of the selected config, or null when none is selected. */
  @Observable()
  public selected: Nullable<string> = null;

  /**
   * View the selected config is shown in.
   */
  @Observable()
  public mode: EConfigsDocumentMode = EConfigsDocumentMode.AUTHORED;

  /**
   * Place a panel asked the view to show, or null when none is pending.
   */
  @Observable()
  public revealed: Nullable<TConfigsReveal> = null;

  /**
   * Section the Scheme panel explains, or null when none is selected.
   *
   * Unlike `revealed`, it stays after the view scrolls to it.
   */
  @Observable()
  public selectedSection: Nullable<string> = null;

  /** Lines and structure of the selected config. */
  @Observable()
  public document: AsyncState<ConfigsDocument> = AsyncState.idle();

  /**
   * Entry point the selected config is judged against, or null when none reaches it.
   *
   * It is the first in project order, which the backend resolved the structure against. The structure names the others.
   */
  @Computed()
  public get entry(): Nullable<string> {
    return this.document.value?.structure.entryPoints[0] ?? null;
  }

  /**
   * Parse error of the selected config as `line:column message`, or null when it parsed.
   */
  @Computed()
  public get parseError(): Nullable<string> {
    const error: Nullable<LtxStructureParseError> = this.document.value?.structure.parseError ?? null;

    return error ? `${error.line}:${error.column} ${error.message}` : null;
  }

  public constructor(
    private readonly projectService: ConfigsProjectService = inject(ConfigsProjectService),
    private readonly resolvedService: ConfigsResolvedService = inject(ConfigsResolvedService),
    private readonly findingsService: ConfigsFindingsService = inject(ConfigsFindingsService),
    private readonly schemeService: ConfigsSchemeService = inject(ConfigsSchemeService)
  ) {}

  /**
   * Selects a config of the open project and reads it.
   *
   * @param path - Engine path of the config.
   */
  @LatestFlow("document")
  public *select(path: string): TFlow {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;

    if (!sessionId) {
      this.log.error("Cannot read a config with no project open:", path);

      return;
    }

    const timer: Timer = new Timer();

    this.selected = path;
    this.document = this.document.asLoading();

    try {
      const { value: document }: SessionSnapshot<ConfigsDocument> = yield* call(
        configsCommands.readDocument({ path, sessionId })
      );

      this.document = this.document.asReady(document);

      this.log.info("Config read:", path, document.findings.length, "findings, in", formatDuration(timer.elapsed()));
    } catch (error) {
      this.log.error("Failed to read the config:", path, "after", formatDuration(timer.elapsed()), error);

      // The config stays selected, so its row stays highlighted and `retry` can read it again.
      this.document = this.document.asFailed(transformError(error));
    }
  }

  /**
   * Reads the selected config again.
   */
  public async retry(): Promise<void> {
    if (this.selected) {
      await this.select(this.selected);
    }
  }

  /**
   * Cancels the read and clears the selection, the document, its resolution, findings and scheme report.
   *
   * The project stays open with its backend caches.
   */
  public clear(): void {
    cancelFlow(this, "document");

    runInAction(() => {
      this.selected = null;
      this.selectedSection = null;
      this.document = this.document.asIdle(null);
    });

    this.resolvedService.clear();
    this.findingsService.clear();
    this.schemeService.clear();
  }

  /**
   * Asks the open view to show a section, and selects it for the Scheme panel.
   *
   * @param name - Section name as the view shows it.
   */
  public revealSection(name: string): void {
    runInAction(() => {
      this.revealed = { kind: "section", section: name };
      this.selectedSection = name;
    });
  }

  /**
   * Selects a section without scrolling the view.
   *
   * @param name - Clicked section, or null when the click was outside any.
   */
  public selectSection(name: Nullable<string>): void {
    runInAction(() => {
      this.selectedSection = name;
    });
  }

  /**
   * Opens a config in the authored view at one line.
   *
   * @param path - Engine path of the config.
   * @param line - Line to show, from one.
   */
  public async openAt(path: string, line: number): Promise<void> {
    this.setMode(EConfigsDocumentMode.AUTHORED);

    if (this.selected !== path || !this.document.isReady) {
      try {
        await this.select(path);
      } catch {
        // A later selection superseded the read, so this jump is stale. A failed read does not throw: `select` keeps
        // its error in `document`.
        return;
      }
    }

    if (this.selected === path && this.document.isReady) {
      runInAction(() => {
        this.revealed = { kind: "line", line };
      });
    }
  }

  /**
   * Clears a reveal the view has used, so the same place can be requested again.
   */
  public clearRevealed(): void {
    runInAction(() => {
      this.revealed = null;
    });
  }

  /**
   * Switches the view of the selected config.
   *
   * @param mode - View to show.
   */
  public setMode(mode: EConfigsDocumentMode): void {
    runInAction(() => {
      this.mode = mode;
    });
  }
}
