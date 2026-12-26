import { inject, Injectable, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, Observable, reaction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { ConfigsDeclarationSearch } from "@xrf/ipc/types/xrf-editor-configs";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";

/**
 * Search query as typed; an empty field is not searched for.
 */
export interface IConfigsFindQuery {
  /** Section name without brackets or operation prefix. */
  section: string;
  /** Field name without operation prefix. */
  field: string;
  /** Text a written value must contain. */
  value: string;
}

/**
 * Service that finds the statements writing a section, a field or a value in the open project.
 *
 * It searches declarations and patches as written, not the resolved result. The last answer stays while the panel is
 * closed.
 */
@Injectable()
export class ConfigsFindService {
  /** Query with every field empty. */
  private static readonly EMPTY_QUERY: IConfigsFindQuery = { field: "", section: "", value: "" };

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Query shown in the panel, searched or not. */
  @Observable()
  public query: IConfigsFindQuery = ConfigsFindService.EMPTY_QUERY;

  /** Result of the last search. */
  @Observable()
  public results: AsyncState<ConfigsDeclarationSearch> = AsyncState.idle();

  private stopFollowing: Nullable<() => void> = null;

  public constructor(private readonly projectService: ConfigsProjectService = inject(ConfigsProjectService)) {}

  @OnProvision()
  public onProvision(): void {
    this.stopFollowing?.();
    // Rows point to files and lines of one session, which may have moved in another.
    this.stopFollowing = reaction(
      () => this.projectService.project.sessionId,
      () => this.clear()
    );
  }

  @OnDeprovision()
  public onDeprovision(): void {
    this.stopFollowing?.();
    this.stopFollowing = null;
  }

  /**
   * Changes fields of the query without searching.
   *
   * @param query - Fields to replace.
   */
  @BoundAction()
  public setQuery(query: Partial<IConfigsFindQuery>): void {
    this.query = { ...this.query, ...query };
  }

  /**
   * Searches the open project for the current query; an empty query clears the result.
   */
  @LatestFlow("results")
  public *find(): TFlow {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;
    const section: Nullable<string> = ConfigsFindService.toAsked(this.query.section);
    const field: Nullable<string> = ConfigsFindService.toAsked(this.query.field);
    const value: Nullable<string> = ConfigsFindService.toAsked(this.query.value);

    if (!sessionId) {
      this.log.error("Cannot search configs with no project open");

      return;
    }

    // The backend refuses an empty query.
    if (section === null && field === null && value === null) {
      this.results = this.results.asIdle(null);

      return;
    }

    const timer: Timer = new Timer();

    this.results = this.results.asLoading();

    try {
      const { value: found }: SessionSnapshot<ConfigsDeclarationSearch> = yield* call(
        configsCommands.findDeclarations({ field, section, sessionId, value })
      );

      this.results = this.results.asReady(found);

      this.log.info("Declarations found:", found.total, "in", formatDuration(timer.elapsed()));
    } catch (error) {
      this.log.error("Failed to search the configs after", formatDuration(timer.elapsed()), error);

      this.results = this.results.asFailed(transformError(error));
    }
  }

  /**
   * Searches for every header of one section, replacing the current query.
   *
   * @param section - Section name, as the document names it.
   */
  public async findSection(section: string): Promise<void> {
    this.setQuery({ ...ConfigsFindService.EMPTY_QUERY, section });

    await this.find();
  }

  /**
   * Cancels the search and clears the query and its result.
   */
  @BoundAction()
  public clear(): void {
    cancelFlow(this, "results");

    this.query = ConfigsFindService.EMPTY_QUERY;
    this.results = this.results.asIdle(null);
  }

  /**
   * Converts a query field to the backend's form.
   *
   * Text is not trimmed: `[ wpn_base ]` is a section of its own, and `ltx find` treats it the same way.
   *
   * @param typed - Text of the field.
   * @returns The text as typed, or null when it is empty.
   */
  private static toAsked(typed: string): Nullable<string> {
    return typed === "" ? null : typed;
  }
}
