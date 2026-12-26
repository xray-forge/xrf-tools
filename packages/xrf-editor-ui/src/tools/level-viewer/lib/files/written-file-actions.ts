import { TFlow } from "@xrf/flow";
import { systemCommands } from "@xrf/ipc/commands/system";
import { Nullable } from "@xrf/types";

import { CommandReporter } from "@/core/operations/lib/command-reporter";
import { copyLevelViewerImage, ILevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";

/**
 * Names of a written file, as in `Show screenshot report` in the log and `Could not show the screenshot's report`.
 */
export interface IWrittenFileNouns {
  /** Name in log lines: `screenshot report`. */
  name: string;
  /** Name in failure notices when it differs from `name`: `screenshot's report`. */
  notice?: string;
}

/**
 * File of a {@link WrittenFileActions}, with its names.
 */
export interface IWrittenFileActionsOptions<T> {
  nouns: IWrittenFileNouns;
  /** Returns the current file, or null for none; read when an action starts. */
  current: () => Nullable<T>;
  /** Returns the path of a file on disk. */
  toPath: (file: T) => string;
}

/**
 * Delete, reveal and copy actions on a file the level viewer wrote, each reported as one command.
 *
 * An action uses the current file when it starts and does nothing without one. The owner runs them with `yield*` inside
 * its flows, which decide what supersedes what.
 */
export class WrittenFileActions<T> {
  /**
   * Creates the actions on a file.
   *
   * @param reporter - Reporter of the owning service, so log lines and notices name the service and its tool.
   * @param options - File to act on, with its names.
   */
  public constructor(
    private readonly reporter: CommandReporter,
    private readonly options: IWrittenFileActionsOptions<T>
  ) {}

  /**
   * Deletes the file permanently.
   *
   * @returns Whether a file was deleted.
   */
  public *remove(command: (file: T) => Promise<unknown>): TFlow<boolean> {
    const file: Nullable<T> = this.options.current();

    if (!file) {
      return false;
    }

    const { error } = yield* this.reporter.run({
      name: `Delete ${this.name}`,
      subject: this.options.toPath(file),
      command: () => command(file),
      failure: `Could not delete the ${this.notice}`,
    });

    return !error;
  }

  /**
   * Shows the file selected in its directory.
   */
  public *reveal(): TFlow {
    yield* this.attempt(`Show ${this.name}`, `Could not show the ${this.notice}`, (file: T) =>
      systemCommands.revealPath(this.options.toPath(file))
    );
  }

  /**
   * Copies the file's path to the clipboard.
   */
  public *copyPath(): TFlow {
    yield* this.attempt(`Copy ${this.name} path`, `Could not copy the ${this.notice}'s path`, (file: T) =>
      navigator.clipboard.writeText(this.options.toPath(file))
    );
  }

  /**
   * Copies the file's image to the clipboard.
   */
  public *copyImage(toImage: (file: T) => ILevelViewerImage): TFlow {
    yield* this.attempt(`Copy ${this.name}`, `Could not copy the ${this.notice}`, (file: T) =>
      copyLevelViewerImage(toImage(file))
    );
  }

  /**
   * Runs another action on the file, reported as one command.
   *
   * @param name - Name of the action in log lines.
   * @param failure - Title of the failure notice.
   * @param action - Action to run on the current file.
   */
  public *attempt(name: string, failure: string, action: (file: T) => Promise<unknown>): TFlow {
    const file: Nullable<T> = this.options.current();

    if (file) {
      yield* this.reporter.run({ name, subject: this.options.toPath(file), command: () => action(file), failure });
    }
  }

  private get name(): string {
    return this.options.nouns.name;
  }

  private get notice(): string {
    return this.options.nouns.notice ?? this.options.nouns.name;
  }
}
