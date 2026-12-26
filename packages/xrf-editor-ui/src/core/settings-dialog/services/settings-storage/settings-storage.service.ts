import { Injectable } from "@wirestate/core";
import { LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { systemCommands } from "@xrf/ipc/commands/system";
import { AppCacheEviction } from "@xrf/ipc/types/xrf-cache";
import { EditorStorageUsage, EEditorStorageKind } from "@xrf/ipc/types/xrf-editor-system";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { CommandReporter } from "@/core/operations/lib/command-reporter";
import { pruneAppCache } from "@/core/settings/lib/app-cache";

/**
 * Service that measures, clears, prunes and reveals the application's directory on disk.
 */
@Injectable()
export class SettingsStorageService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Last measured use of the directory by kind, kept while it is measured again. */
  public readonly usage: CommandOperation<EditorStorageUsage> = new CommandOperation(this.log);

  /** Result of the last manual prune, cleared when the section opens again. */
  public readonly prune: CommandOperation<AppCacheEviction> = new CommandOperation(this.log);

  /** Reporter of the clear and reveal commands. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /**
   * Clears the last prune result and measures the directory, when the section opens.
   */
  @LatestFlow("usage")
  public *show(): TFlow {
    this.prune.reset();

    yield* this.measure();
  }

  /**
   * Clears one kind, then measures the directory again even when clearing fails.
   *
   * Reopening the section does not cancel it, and a clear requested while one runs is ignored.
   */
  @LeadingFlow()
  public *clear(kind: EEditorStorageKind): TFlow {
    yield* this.reporter.run({
      name: "Clear application storage",
      subject: kind,
      command: () => systemCommands.clearEditorStorage(kind),
      failure: "Could not clear the application's storage",
    });

    yield* this.measure();
  }

  /**
   * Prunes the caches now by the stored limits, then measures the directory again.
   */
  @LeadingFlow()
  public *pruneNow(): TFlow {
    yield* this.prune.run({
      name: "Tidy application caches",
      command: () => pruneAppCache(true),
      failure: "Could not tidy the application's caches",
    });

    yield* this.measure();
  }

  /**
   * Shows the application's directory in the file manager. Does nothing until it is measured.
   */
  @LeadingFlow()
  public *reveal(): TFlow {
    const root: Nullable<string> = this.usage.value?.root ?? null;

    if (!root) {
      return;
    }

    yield* this.reporter.run({
      name: "Show application folder",
      subject: root,
      command: () => systemCommands.revealPath(root),
      failure: "Could not show the application's folder",
    });
  }

  private *measure(): TFlow {
    yield* this.usage.run({
      name: "Measure application storage",
      command: () => systemCommands.getEditorStorage(),
      failure: "Could not measure the application's storage",
      failureSeverity: ENotificationSeverity.WARNING,
    });
  }
}
