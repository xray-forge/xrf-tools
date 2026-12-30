import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { XrfApplicationError } from "@xrf/errors";
import { cancelFlow, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { xraySpawnCommands } from "@xrf/ipc/commands/xray-spawn";
import { SpawnHeaderChunk } from "@xrf/ipc/types/xray-spawn";
import { ESpawnChunkKind, SpawnChunk, SpawnSessionDescriptor } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { AnyObject, Nullable } from "@xrf/types";

import { CommandOperation } from "@/core/operations/lib/command-operation";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

export interface ISpawnRowSelection {
  /** Kind of the row, shown as the details panel's title. */
  source: string;
  id: string | number;
  row: AnyObject;
}

/**
 * Large chunk of one kind, narrowed from the tagged union `read_chunk` returns.
 */
type TSpawnChunkOf<K extends ESpawnChunkKind> = Extract<SpawnChunk, { kind: `${K}` }>;

/**
 * State of each large chunk, by kind.
 */
type TSpawnLargeChunkStates = { readonly [K in ESpawnChunkKind]: AsyncState<TSpawnChunkOf<K>> };

/**
 * Read operation of each large chunk, by kind.
 */
type TSpawnLargeChunkReads = { readonly [K in ESpawnChunkKind]: CommandOperation<TSpawnChunkOf<K>> };

/**
 * State of every chunk: the header, read with the file, and the large ones.
 */
type TSpawnChunkStates = { readonly header: AsyncState<SpawnHeaderChunk> } & TSpawnLargeChunkStates;

/**
 * Flows that read the large chunks, cancelled when another file is opened.
 */
const CHUNK_LANES = ["loadAlifeSpawn", "loadArtefactSpawn", "loadPatrols", "loadGraphs"] as const;

/**
 * Returns whether a chunk is of the requested kind.
 *
 * @param chunk - Chunk the backend returned.
 * @param kind - Requested kind.
 */
function isSpawnChunkOf<K extends ESpawnChunkKind>(chunk: SpawnChunk, kind: K): chunk is TSpawnChunkOf<K> {
  return chunk.kind === kind;
}

@Injectable()
export class SpawnEditorService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Open spawn file with its header. */
  public readonly file: SessionRootResource<SpawnSessionDescriptor> = new SessionRootResource(this.log, {
    subject: "spawn file",
    close: xraySpawnCommands.closeFile,
    restore: xraySpawnCommands.restoreFile,
    adopted: () => this.forgetChunks(),
  });

  /** Last save or export. */
  public readonly operation: CommandOperation<string> = new CommandOperation(this.log);

  /**
   * Row shown in the details panel.
   */
  @Observable()
  public selectedRow: Nullable<ISpawnRowSelection> = null;

  /** Read of each large chunk, run once on demand. */
  private readonly reads: TSpawnLargeChunkReads = {
    [ESpawnChunkKind.ALIFE_SPAWN]: new CommandOperation(this.log),
    [ESpawnChunkKind.ARTEFACT_SPAWN]: new CommandOperation(this.log),
    [ESpawnChunkKind.PATROLS]: new CommandOperation(this.log),
    [ESpawnChunkKind.GRAPHS]: new CommandOperation(this.log),
  };

  /**
   * Whether a file is opening, closing or being restored.
   */
  @Computed()
  public get isOpening(): boolean {
    return this.file.isLoading;
  }

  /**
   * State of the header and of each large chunk.
   */
  @Computed()
  public get chunks(): TSpawnChunkStates {
    return {
      header: this.file.state.map((file: SpawnSessionDescriptor) => file.header),
      alifeSpawn: this.reads.alifeSpawn.state,
      artefactSpawn: this.reads.artefactSpawn.state,
      patrols: this.reads.patrols.state,
      graphs: this.reads.graphs.state,
    };
  }

  @Computed()
  public get sessionId(): Nullable<SessionId> {
    return this.file.sessionId;
  }

  @Computed()
  public get isOpen(): boolean {
    return this.file.value !== null;
  }

  @Computed()
  public get path(): Nullable<string> {
    return this.file.value?.path ?? null;
  }

  /**
   * Whether an open, a read or a write is in progress that another command would race.
   */
  @Computed()
  public get isBusy(): boolean {
    return this.file.isLoading || Object.values(this.reads).some((read) => read.isLoading) || this.operation.isLoading;
  }

  /**
   * Restores the file the backend still has open.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.file.restore());
  }

  /**
   * Opens a spawn file.
   *
   * @param path - Path of the packed spawn.
   * @returns Whether it opened.
   */
  @BoundAction()
  public open(path: string): Promise<boolean> {
    return flowResult(this.file.open(path, xraySpawnCommands.openFile, path));
  }

  @BoundAction()
  public async close(): Promise<void> {
    if (await flowResult(this.file.close())) {
      this.forgetChunks();
      this.operation.reset();
    }
  }

  /**
   * Writes the open spawn to a file.
   *
   * @param path - File to write.
   * @param isForced - Whether to overwrite an existing file; the backend refuses otherwise.
   */
  @LatestFlow("operation")
  public *saveFile(path: string, isForced: boolean): TFlow {
    const sessionId: Nullable<SessionId> = this.sessionId;

    if (!sessionId) {
      return;
    }

    yield* this.operation.run({
      name: "Save spawn file",
      subject: path,
      command: () => xraySpawnCommands.saveFile(path, sessionId, isForced).then(() => "save"),
      failure: "Could not save spawn file",
      success: () => ({ details: path, title: "Saved spawn file" }),
    });
  }

  /**
   * Exports the open spawn to a directory, one file per chunk.
   *
   * @param path - Directory to write into.
   * @param isForced - Whether to write into an existing directory; the backend refuses otherwise.
   */
  @LatestFlow("operation")
  public *saveUnpackedDirectory(path: string, isForced: boolean): TFlow {
    const sessionId: Nullable<SessionId> = this.sessionId;

    if (!sessionId) {
      return;
    }

    yield* this.operation.run({
      name: "Export spawn file",
      subject: path,
      command: () => xraySpawnCommands.saveUnpackedDirectory(path, sessionId, isForced).then(() => "export"),
      failure: "Could not export spawn file",
      success: () => ({ details: path, title: "Exported spawn file" }),
    });
  }

  /**
   * Dismisses the outcome of the last write.
   */
  @BoundAction()
  public clearOperation(): void {
    this.operation.reset();
  }

  @BoundAction()
  public selectRow(source: string, id: string | number, row: AnyObject): void {
    this.selectedRow = { id, row, source };
  }

  @LeadingFlow()
  public *loadAlifeSpawn(): TFlow {
    yield* this.fetchChunk(ESpawnChunkKind.ALIFE_SPAWN);
  }

  @LeadingFlow()
  public *loadArtefactSpawn(): TFlow {
    yield* this.fetchChunk(ESpawnChunkKind.ARTEFACT_SPAWN);
  }

  @LeadingFlow()
  public *loadPatrols(): TFlow {
    yield* this.fetchChunk(ESpawnChunkKind.PATROLS);
  }

  @LeadingFlow()
  public *loadGraphs(): TFlow {
    yield* this.fetchChunk(ESpawnChunkKind.GRAPHS);
  }

  /**
   * Reads a chunk unless it is already read or being read; a cancelled read can be retried.
   *
   * @param kind - Chunk to read.
   */
  private *fetchChunk<K extends ESpawnChunkKind>(kind: K): TFlow {
    const sessionId: Nullable<SessionId> = this.sessionId;
    const read: CommandOperation<TSpawnChunkOf<K>> = this.reads[kind] as CommandOperation<TSpawnChunkOf<K>>;

    if (!sessionId || read.isLoading || read.state.isReady) {
      return;
    }

    yield* read.run({
      name: `Read spawn ${kind} chunk`,
      subject: this.path,
      command: () => xraySpawnCommands.readChunk(sessionId, kind).then((answer) => toChunkOf(answer, kind)),
      failure: `Could not read the ${kind} chunk`,
    });
  }

  /**
   * Forgets the chunks of the last file and the selected row.
   */
  @BoundAction()
  private forgetChunks(): void {
    // Cancelled as well as reset, or a read in progress would land under the next file.
    for (const lane of CHUNK_LANES) {
      cancelFlow(this, lane);
    }

    for (const read of Object.values(this.reads) as Array<CommandOperation<SpawnChunk>>) {
      read.reset();
    }

    // The selection does not go away with its table.
    this.selectedRow = null;
  }
}

/**
 * Unwraps a chunk of the requested kind.
 *
 * @param answer - Snapshot `read_chunk` returned.
 * @param kind - Requested kind.
 * @returns The chunk.
 * @throws {XrfApplicationError} When the chunk is of another kind.
 */
function toChunkOf<K extends ESpawnChunkKind>(answer: SessionSnapshot<SpawnChunk>, kind: K): TSpawnChunkOf<K> {
  if (!isSpawnChunkOf(answer.value, kind)) {
    throw new XrfApplicationError(`Asked for the ${kind} chunk, read the ${answer.value.kind} chunk`);
  }

  return answer.value;
}
