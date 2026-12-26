import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { requireSessionId } from "@xrf/ipc/session";
import { ArchiveSharedPayload } from "@xrf/ipc/types/xrf-archive";
import { ArchiveExtractDirectoryResult } from "@xrf/ipc/types/xrf-archive-pack";
import { ArchiveStatistics } from "@xrf/ipc/types/xrf-archive-stats";
import {
  ArchiveOverrideReport,
  ArchiveResolution,
  ARCHIVES_JOB_EXTRACT,
  ArchivesExtractRequest,
  ArchiveSubject,
  ArchiveWorldEntry,
  EArchiveSubject,
} from "@xrf/ipc/types/xrf-editor-archives";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { XrayPathCollision, XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IArchiveEntry } from "@/core/archive/lib/entry";
import { listSubjectEntries } from "@/core/archive/lib/subject";
import { describeRoots } from "@/core/assets/lib/roots";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { describeExtractOutcome } from "@/tools/archives-explorer/lib/describe-extract-outcome";

/**
 * Open subject of the archives explorer, its reports and the extractions from it.
 *
 * `ArchivePreviewService` holds the selected file.
 */
@Injectable()
export class ArchivesService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Volume set or mounted world being browsed. A world is listed again after a commit changes it; a volume set never
   * is.
   */
  public readonly subject: SessionRootResource<ArchiveSubject> = new SessionRootResource(this.log, {
    subject: "archives",
    close: archivesCommands.closeSubject,
    restore: archivesCommands.restoreSubject,
    follow: {
      reread: archivesCommands.restoreSubject,
      staleNotice: "Could not list the changed game folder again",
      refreshed: () => this.onListedAgain(),
    },
    adopted: () => this.loadPanels(),
  });

  /** Extraction of one file, answering with the path it wrote. */
  public readonly fileExtraction: CommandOperation<string> = new CommandOperation(this.log);

  /**
   * Extraction of a directory or the whole tree. It can write as much as an unpack, so it is a job that can be
   * cancelled.
   */
  public readonly extraction: JobOperation<ArchiveExtractDirectoryResult> = new JobOperation(this.log, {
    kinds: [ARCHIVES_JOB_EXTRACT],
  });

  /** Paths with more than one copy, and copies that no lookup reaches. */
  public readonly overrides: CommandOperation<ArchiveOverrideReport> = new CommandOperation(this.log);

  /** Payloads that several entries of the open volume set share; never read for a world, which has no name table. */
  public readonly sharedPayloads: CommandOperation<Array<ArchiveSharedPayload>> = new CommandOperation(this.log);

  /** Statistics of the open subject, read on first request and kept while it is open. */
  public readonly statistics: CommandOperation<ArchiveStatistics> = new CommandOperation(this.log);

  /** Sources the open subject searches for an engine path, in order. Read and kept as the statistics are. */
  public readonly resolution: CommandOperation<ArchiveResolution> = new CommandOperation(this.log);

  /**
   * Files of the open subject; empty when nothing is open.
   */
  @Computed()
  public get entries(): Array<IArchiveEntry> {
    return listSubjectEntries(this.subject.value);
  }

  /**
   * Engine paths with more than one copy, each with the copy the engine loads first.
   */
  @Computed()
  public get overridden(): Array<ArchiveWorldEntry> {
    return this.overrides.value?.overridden ?? [];
  }

  /**
   * Copies that no engine lookup reaches.
   */
  @Computed()
  public get unreachable(): Array<XrayPathCollision> {
    return this.overrides.value?.unreachable ?? [];
  }

  /**
   * Whether a file or a directory is being extracted, including a run found after a reload.
   */
  @Computed()
  public get isWriting(): boolean {
    return this.fileExtraction.isLoading || this.extraction.isRunning;
  }

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.subject.restore());
  }

  /**
   * Opens one `.db` volume, or every volume below a directory.
   *
   * @param path - Volume, or directory of volumes.
   * @returns Whether the set opened.
   */
  @BoundAction()
  public openVolumes(path: string): Promise<boolean> {
    this.forgetReports();

    return flowResult(this.subject.open(path, archivesCommands.openVolumes, path));
  }

  /**
   * Opens a game directory as the engine mounts it, with loose `gamedata` files ahead of the archives.
   *
   * @param roots - Roots to mount.
   * @returns Whether the world opened.
   */
  @BoundAction()
  public openWorld(roots: XrayRoots): Promise<boolean> {
    this.forgetReports();

    return flowResult(this.subject.open(describeRoots(roots), archivesCommands.openWorld, roots));
  }

  @BoundAction()
  public async close(): Promise<void> {
    if (await flowResult(this.subject.close())) {
      this.forgetReports();
    }
  }

  /**
   * Extracts one file. Does nothing while another extraction runs.
   *
   * @param entry - File to extract.
   * @param destination - Output file path.
   */
  @LeadingFlow("fileExtraction")
  public *extractFile(entry: IArchiveEntry, destination: string): TFlow {
    if (this.isWriting) {
      return;
    }

    yield* this.fileExtraction.run({
      name: "Extract archive file",
      subject: destination,
      command: () =>
        archivesCommands.extractFile(this.requireSubjectSession(), entry.name, destination).then(() => destination),
      failure: `Could not extract ${entry.name}`,
      success: () => ({ details: destination, title: `Extracted ${entry.name}` }),
    });
  }

  /**
   * Extracts the files below a directory.
   *
   * @param extract - Engine path of the directory, empty for the whole tree; the output directory; and whether existing
   *   files are replaced, which the backend refuses otherwise.
   * @returns Outcome of the run, or null when another extraction was running and none started.
   */
  @LeadingFlow("extraction")
  public *extractDirectory(
    extract: Omit<ArchivesExtractRequest, "sessionId">
  ): TFlow<Nullable<TCommandCompletion<ArchiveExtractDirectoryResult>>> {
    if (this.isWriting) {
      return null;
    }

    const { prefix, destination } = extract;

    this.log.info("Extracting directory:", prefix || "<root>", destination);

    const request: ArchivesExtractRequest = { ...extract, sessionId: this.requireSubjectSession() };

    return yield* this.extraction.run({
      kind: ARCHIVES_JOB_EXTRACT,
      invoke: (id: string, progress) => archivesCommands.extractDirectory(request, id, progress),
      describe: (outcome: IJobOutcome<ArchiveExtractDirectoryResult>): IJobNotice =>
        describeExtractOutcome(prefix, destination, outcome),
    });
  }

  /**
   * Clears the outcomes of the last extractions.
   */
  @BoundAction()
  public clearExtractions(): void {
    this.fileExtraction.reset();
    this.extraction.reset();
  }

  /**
   * Reads the statistics of the open subject, unless they are read or being read.
   */
  @LatestFlow("statistics")
  public *loadStatistics(): TFlow {
    if (!this.statistics.value && !this.statistics.isLoading) {
      yield* this.readReport(
        this.statistics,
        "Describe archives statistics",
        "Could not describe what the archives hold",
        archivesCommands.describeStatistics
      );
    }
  }

  /**
   * Reads the search order of the open subject, unless it is read or being read.
   */
  @LatestFlow("resolution")
  public *loadResolution(): TFlow {
    if (!this.resolution.value && !this.resolution.isLoading) {
      yield* this.readReport(
        this.resolution,
        "Describe archives resolution",
        "Could not describe where the archives look for a file",
        archivesCommands.describeResolution
      );
    }
  }

  /**
   * Clears every report of the subject and cancels reads in progress, so the next subject shows none of them.
   */
  @BoundAction()
  private forgetReports(): void {
    cancelFlow(this, "overrides");
    this.overrides.reset();
    this.sharedPayloads.reset();
    this.forgetDialogReports();
  }

  /**
   * Clears the reports of the dialogs and cancels their reads. The next request reads them again.
   */
  @BoundAction()
  private forgetDialogReports(): void {
    cancelFlow(this, "statistics");
    cancelFlow(this, "resolution");
    this.statistics.reset();
    this.resolution.reset();
  }

  /**
   * Refreshes the reports after a world is listed again. The dialogs' reports are read on their next request.
   */
  @BoundAction()
  private onListedAgain(): void {
    this.forgetDialogReports();

    void flowResult(this.reloadPanels());
  }

  /**
   * Reads the side panels' reports again; a later call supersedes it.
   */
  @LatestFlow("overrides")
  private *reloadPanels(): TFlow {
    yield* this.loadPanels();
  }

  /**
   * Reads the side panels' reports of the open subject.
   *
   * It has no flow lane, so it is cancelled with the flow that calls it, such as an open superseded by the next one.
   */
  private *loadPanels(): TFlow {
    yield* this.readReport(
      this.overrides,
      "List archive overrides",
      "Could not list the overridden archive files",
      archivesCommands.listOverrides
    );

    // A world has no name table to derive shared payloads from.
    if (this.subject.value?.kind === EArchiveSubject.VOLUMES) {
      yield* this.readReport(
        this.sharedPayloads,
        "List archive shared payloads",
        "Could not list the archives' shared payloads",
        archivesCommands.listSharedPayloads
      );
    }
  }

  /**
   * Reads one report of the open subject.
   *
   * @param report - Operation that holds the report.
   * @param name - Name of the read in the log.
   * @param failure - Title of the failure notice.
   * @param query - Backend query, given the session of the subject.
   */
  private *readReport<T>(
    report: CommandOperation<T>,
    name: string,
    failure: string,
    query: (sessionId: SessionId) => Promise<SessionSnapshot<T>>
  ): TFlow {
    yield* report.run({
      name,
      failure,
      command: () => query(this.requireSubjectSession()).then((answer: SessionSnapshot<T>) => answer.value),
    });
  }

  /**
   * Returns the session of the open subject, which every read and write names.
   */
  private requireSubjectSession(): SessionId {
    return requireSessionId(this.subject.snapshot);
  }
}
