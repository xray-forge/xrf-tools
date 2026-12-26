import { inject, Injectable } from "@wirestate/core";
import { Computed, Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { LtxResolvedIndex, LtxResolvedIndexEntry, LtxResolvedSection } from "@xrf/ipc/types/xrf-ltx-inspect";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";

/**
 * Service that resolves one entry point: an index of its sections, then their bodies as they are requested.
 */
@Injectable()
export class ConfigsResolvedService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Entry point being resolved, or null when there is none. */
  @Observable()
  public entry: Nullable<string> = null;

  /** Every section of the resolution, with its field count. */
  @Observable()
  public index: AsyncState<LtxResolvedIndex> = AsyncState.idle();

  /** Counter raised whenever `sections` changes, by a landed page or a reset. */
  @Observable()
  public revision: number = 0;

  /** Section bodies read so far, by name. Not observable: read `revision` with it. */
  public readonly sections: Map<string, LtxResolvedSection> = new Map();

  /**
   * Config the view is narrowed to, or null for the whole root.
   */
  @Observable()
  public narrowedTo: Nullable<string> = null;

  /** Sections requested but not answered yet, so none is requested twice. */
  private readonly pending: Set<string> = new Set();

  /**
   * Number of the current opening, raised even when the same entry point opens again.
   *
   * A page requested by an earlier opening is dropped.
   */
  private generation: number = 0;

  /**
   * Whether an index is held, so the resolved view can be shown.
   */
  @Computed()
  public get isReady(): boolean {
    return this.index.value !== null;
  }

  /**
   * Sections the view shows: the whole root, or only those the narrowed config declares.
   */
  @Computed()
  public get visibleSections(): Array<LtxResolvedIndexEntry> {
    const sections: Array<LtxResolvedIndexEntry> = this.index.value?.sections ?? [];

    return this.narrowedTo ? sections.filter((section) => section.origin === this.narrowedTo) : sections;
  }

  public constructor(private readonly projectService: ConfigsProjectService = inject(ConfigsProjectService)) {}

  /**
   * Narrows the view to the sections one config declares.
   *
   * @param path - Engine path of the config, or null for the whole root.
   */
  public narrowTo(path: Nullable<string>): void {
    runInAction(() => {
      this.narrowedTo = path;
    });
  }

  /**
   * Resolves an entry point and reads its index, unless it is already held.
   *
   * @param entry - Engine path of the entry point.
   */
  @LatestFlow("index")
  public *open(entry: string): TFlow {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;

    if (!sessionId) {
      this.log.error("Cannot resolve an entry point with no project open:", entry);

      return;
    }

    if (this.entry === entry && this.index.isReady) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Resolving config entry point:", entry);
    this.reset(entry);
    this.index = this.index.asLoading();

    try {
      const { value: index }: SessionSnapshot<LtxResolvedIndex> = yield* call(
        configsCommands.listResolvedSections({ entry, sessionId })
      );

      this.log.info("Resolved", entry, "to", index.sections.length, "sections, in", formatDuration(timer.elapsed()));

      this.index = this.index.asReady(index);
    } catch (error) {
      this.log.error("Failed to resolve the entry point:", entry, "after", formatDuration(timer.elapsed()), error);

      this.index = this.index.asFailed(transformError(error));
    }
  }

  /**
   * Reads the bodies of the sections scrolled into view.
   *
   * It is not a flow, because a later request must neither cancel a page for another part of the document nor be
   * ignored.
   *
   * @param names - Sections to read, in any order; those held or in flight are skipped.
   */
  public async request(names: ReadonlyArray<string>): Promise<void> {
    const sessionId: Nullable<string> = this.projectService.project.sessionId;
    const entry: Nullable<string> = this.entry;
    const generation: number = this.generation;

    if (!sessionId || !entry) {
      return;
    }

    const wanted: Array<string> = names.filter((name: string) => !this.sections.has(name) && !this.pending.has(name));

    if (!wanted.length) {
      return;
    }

    for (const name of wanted) {
      this.pending.add(name);
    }

    try {
      const { value: sections }: SessionSnapshot<Array<LtxResolvedSection>> =
        await configsCommands.readResolvedSections({
          entry,
          names: wanted,
          sessionId,
        });

      runInAction(() => {
        // The same entry point can be opened again while an earlier read is in flight.
        if (this.generation !== generation) {
          return;
        }

        for (const section of sections) {
          this.sections.set(section.name, section);
        }

        this.revision += 1;
      });
    } catch (error) {
      this.log.error("Failed to read resolved sections of:", entry, error);
    } finally {
      if (this.generation === generation) {
        for (const name of wanted) {
          this.pending.delete(name);
        }
      }
    }
  }

  /**
   * Cancels the index read, drops pending pages and clears the resolution.
   */
  public clear(): void {
    cancelFlow(this, "index");
    runInAction(() => this.reset(null));
  }

  /**
   * Drops everything held for the previous entry point and its pending pages.
   *
   * @param entry - Entry point that replaces it, or null for none.
   */
  private reset(entry: Nullable<string>): void {
    this.generation += 1;
    this.entry = entry;
    this.index = this.index.asIdle(null);
    this.sections.clear();
    this.pending.clear();
    this.revision += 1;
  }
}
