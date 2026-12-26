import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { ArchiveDescriptor, ArchiveFileDescriptor } from "@xrf/ipc/types/xrf-archive";
import { AudioTransportId } from "@xrf/ipc/types/xrf-audio";
import { ArchiveSubject, ArchiveWorldEntry, EArchiveSubject } from "@xrf/ipc/types/xrf-editor-archives";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { EXrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { EPathEntryKind } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";

import { IArchiveEntry } from "@/core/archive/lib/entry";
import { getArchiveVolumeOf } from "@/core/archive/lib/files";
import { getArchivePreviewSupport, TArchivePreviewSupport } from "@/core/archive/lib/preview";
import { TArchiveContent, TArchiveSelection } from "@/core/archive/lib/selection";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

import { ArchiveContentReader } from "./archive-preview.service.content";

/**
 * Empty selection, also shown when the subject changed after a selection was made.
 */
const NOTHING_SELECTED: TArchiveSelection = { kind: "none" };

/**
 * Selection of the explorer, with the subject it was made in.
 */
interface IArchivePreviewView {
  /** Session of the subject the selection was made in. The selection does not show in any other session. */
  sessionId: Nullable<SessionId>;
  selection: TArchiveSelection;
}

/**
 * Selected file or directory of the open subject, and the content read for its preview.
 *
 * Both belong to the session they were made in, so opening or closing a subject hides them.
 */
@Injectable()
export class ArchivePreviewService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Content of the selected file, as its preview draws it. */
  private readonly read: CommandOperation<TArchiveContent> = new CommandOperation(this.log);

  /** Stateless reader of every kind of content. */
  private readonly reader: ArchiveContentReader = new ArchiveContentReader();

  @Observable()
  private view: IArchivePreviewView = { selection: NOTHING_SELECTED, sessionId: null };

  /** Session the content was read from. */
  @Observable()
  private readFor: Nullable<SessionId> = null;

  public constructor(private readonly archivesService: ArchivesService = inject(ArchivesService)) {}

  /**
   * Selected file or directory, or none.
   */
  @Computed()
  public get selection(): TArchiveSelection {
    return this.held.selection;
  }

  /**
   * Content of the selected file; idle when it was read from another session.
   */
  @Computed()
  public get content(): AsyncState<TArchiveContent> {
    return this.readFor !== null && this.readFor === this.archivesService.subject.sessionId
      ? this.read.state
      : AsyncState.idle();
  }

  /**
   * Selected file, or null.
   */
  @Computed()
  public get selectedEntry(): Nullable<IArchiveEntry> {
    return this.selection.kind === EPathEntryKind.FILE ? this.selection.entry : null;
  }

  /**
   * Name-table descriptor of the selected file, or null when a world is open or no file is selected.
   *
   * It is looked up here, so that a selection has one shape for both kinds of subject.
   */
  @Computed()
  public get selectedDescriptor(): Nullable<ArchiveFileDescriptor> {
    const subject: Nullable<ArchiveSubject> = this.archivesService.subject.value;
    const entry: Nullable<IArchiveEntry> = this.selectedEntry;

    if (!entry || subject?.kind !== EArchiveSubject.VOLUMES) {
      return null;
    }

    return subject.project.files[entry.name] ?? null;
  }

  /**
   * World entry of the selected file, with its container and shadowed copies, or null when a volume set is open or no
   * file is selected.
   */
  @Computed()
  public get selectedWorldEntry(): Nullable<ArchiveWorldEntry> {
    const subject: Nullable<ArchiveSubject> = this.archivesService.subject.value;
    const entry: Nullable<IArchiveEntry> = this.selectedEntry;

    if (!entry || subject?.kind !== EArchiveSubject.WORLD) {
      return null;
    }

    return subject.world.files.find((candidate: ArchiveWorldEntry) => candidate.name === entry.name) ?? null;
  }

  /**
   * Location of the selected file's bytes and the copies it hides, or null when no file is selected or its volume is
   * not found.
   */
  @Computed()
  public get selectedOrigin(): Nullable<ArchiveWorldEntry> {
    const entry: Nullable<IArchiveEntry> = this.selectedEntry;
    const subject: Nullable<ArchiveSubject> = this.archivesService.subject.value;

    if (!entry) {
      return null;
    }

    if (subject?.kind === EArchiveSubject.WORLD) {
      return this.selectedWorldEntry;
    }

    const volume: Nullable<ArchiveDescriptor> = getArchiveVolumeOf(subject?.project ?? null, this.selectedDescriptor);

    if (!volume) {
      return null;
    }

    return {
      container: { kind: EXrayAssetContainer.ARCHIVE, path: volume.path },
      name: entry.name,
      shadowed:
        this.archivesService.overridden.find((candidate: ArchiveWorldEntry) => candidate.name === entry.name)
          ?.shadowed ?? [],
      sizeReal: entry.sizeReal,
    };
  }

  /**
   * View of the open subject; empty when the selection was made in another session.
   */
  @Computed()
  private get held(): IArchivePreviewView {
    const sessionId: Nullable<SessionId> = this.archivesService.subject.sessionId;

    return this.view.sessionId === sessionId ? this.view : { selection: NOTHING_SELECTED, sessionId };
  }

  /**
   * Selects a file and reads it for its preview; a later selection cancels the read.
   *
   * Does nothing while the explorer writes to disk, because a write cannot be abandoned as a read can.
   *
   * @param entry - File to select.
   */
  @LatestFlow("content")
  public *selectFile(entry: IArchiveEntry): TFlow {
    if (this.archivesService.isWriting) {
      return;
    }

    this.log.info("Select archive file:", entry.name);

    this.view = { ...this.held, selection: { entry, kind: EPathEntryKind.FILE } };

    yield* this.readSelected(entry);
  }

  /**
   * Selects a file by name; does nothing when the open subject no longer lists it.
   *
   * @param name - Entry name as the open subject lists it.
   */
  @BoundAction()
  public selectFileByName(name: string): void {
    const entry: Optional<IArchiveEntry> = this.archivesService.entries.find(
      (candidate: IArchiveEntry) => candidate.name === name
    );

    if (entry) {
      void this.selectFile(entry);
    } else {
      this.log.info("Referenced archive file is no longer listed:", name);
    }
  }

  /**
   * Selects a directory and clears the outcomes of the last writes. Does nothing while the explorer writes to disk.
   *
   * @param path - Engine path of the directory; empty for the tree root.
   */
  @BoundAction()
  public selectDirectory(path: string): void {
    if (this.archivesService.isWriting) {
      return;
    }

    cancelFlow(this, "content");

    this.read.reset();
    this.view = { ...this.held, selection: { kind: EPathEntryKind.DIRECTORY, path } };
    this.archivesService.clearExtractions();
  }

  /**
   * Opens a previewed sound in the application's audio.
   *
   * @param audio - Content of the sound's preview.
   * @returns Transport that plays it, which the caller must close.
   */
  public openAudio(audio: TArchiveContent & { kind: "audio" }): Promise<AudioTransportId> {
    return archivesCommands.openAudioPreview(audio.sessionId, audio.name);
  }

  /**
   * Reads the selected file again after a failure.
   */
  @LatestFlow("content")
  public *retry(): TFlow {
    const entry: Nullable<IArchiveEntry> = this.selectedEntry;

    if (entry) {
      yield* this.readSelected(entry);
    }
  }

  /**
   * Clears the selection and the outcomes of the last writes.
   */
  @BoundAction()
  public clearSelection(): void {
    cancelFlow(this, "content");

    this.read.reset();
    this.view = { ...this.held, selection: NOTHING_SELECTED };
    this.archivesService.clearExtractions();
  }

  /**
   * Reads a file for its preview. A model or a file over the size limit is not read here.
   *
   * @param entry - Selected file.
   */
  private *readSelected(entry: IArchiveEntry): TFlow {
    const sessionId: Nullable<SessionId> = this.held.sessionId;
    const support: TArchivePreviewSupport = getArchivePreviewSupport(entry);

    this.read.reset();

    if (!sessionId) {
      return;
    }

    switch (support.kind) {
      case "audio":
      case "texture":
      case "image":
        return yield* this.readContent(sessionId, entry, support.kind);
      case "supported":
        return yield* this.readContent(sessionId, entry, "text");
      case "description":
        return yield* this.readContent(sessionId, entry, "description");
      case "model":
      case "too-large":
        return;
    }
  }

  /**
   * Reads the content of a file into the preview.
   *
   * @param sessionId - Session of the open subject.
   * @param entry - File to read.
   * @param kind - Kind of content to read.
   */
  private *readContent(sessionId: SessionId, entry: IArchiveEntry, kind: TArchiveContent["kind"]): TFlow {
    this.readFor = sessionId;

    yield* this.read.run({
      name: `Read archive ${kind}`,
      subject: entry.name,
      command: () => this.reader.read(sessionId, entry, kind),
      failure: `Could not read ${entry.name}`,
    });
  }
}
