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
 * What the application keeps in its own directory on disk: measuring it by kind, clearing what is rebuilt on its own,
 * pruning the caches by the stored limits, and showing the directory.
 */
@Injectable()
export class SettingsStorageService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The directory by kind, as last measured; the previous measure shown while the next runs. */
  public readonly usage: CommandOperation<EditorStorageUsage> = new CommandOperation(this.log);

  /** What the last prune asked here did, until the section shows again. */
  public readonly prune: CommandOperation<AppCacheEviction> = new CommandOperation(this.log);

  /** Reports the clears and the directory shown. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /** Measures the directory for a section just shown, forgetting the prune said under the last one. */
  @LatestFlow("usage")
  public *show(): TFlow {
    this.prune.reset();

    yield* this.measure();
  }

  /**
   * Clears one kind, then measures the directory again either way. It runs in its own lane, so reopening the section
   * never cancels it; a clear asked while one runs is ignored.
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

  /** Prunes the caches now by the stored limits, then measures the directory again. */
  @LeadingFlow()
  public *pruneNow(): TFlow {
    yield* this.prune.run({
      name: "Tidy application caches",
      command: () => pruneAppCache(true),
      failure: "Could not tidy the application's caches",
    });

    yield* this.measure();
  }

  /** Shows the application's directory in the file manager, once it is measured. */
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
