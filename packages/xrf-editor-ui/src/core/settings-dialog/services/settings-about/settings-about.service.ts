import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { renderCommands } from "@xrf/ipc/commands/render";
import { systemCommands } from "@xrf/ipc/commands/system";
import { BuildInfo } from "@xrf/ipc/types/xrf-build-info";
import { HostInfo } from "@xrf/ipc/types/xrf-editor-system";
import { EnvFlagReading } from "@xrf/ipc/types/xrf-env-flags";
import { RenderLibraries } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";

import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { ICommandReport } from "@/core/operations/lib/command-reporter";

/**
 * Service that reads the backend's details for the About section.
 *
 * They do not change while the application runs, so each is read once. A failed read is retried the next time the
 * section shows.
 */
@Injectable()
export class SettingsAboutService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Version and origin of the running build. */
  public readonly build: CommandOperation<BuildInfo> = new CommandOperation(this.log);

  /** Machine and runtime details, as found at startup. */
  public readonly host: CommandOperation<HostInfo> = new CommandOperation(this.log);

  /** Environment variables the application reads, with their values in this run. */
  public readonly variables: CommandOperation<Array<EnvFlagReading>> = new CommandOperation(this.log);

  /** Graphics libraries of the renderer, including the DLSS version. */
  public readonly libraries: CommandOperation<RenderLibraries> = new CommandOperation(this.log);

  /**
   * Reads every detail that is not known yet.
   */
  @LeadingFlow()
  public *read(): TFlow {
    yield* this.readOnce(this.build, {
      name: "Read build info",
      command: () => systemCommands.getBuildInfo(),
      failure: "Could not read the build",
    });
    yield* this.readOnce(this.host, {
      name: "Read host info",
      command: () => systemCommands.getHostInfo(),
      failure: "Could not read the environment",
    });
    yield* this.readOnce(this.variables, {
      name: "Read environment variables",
      command: () => systemCommands.getEnvironmentFlags(),
      failure: "Could not read the environment variables",
    });
    yield* this.readOnce(this.libraries, {
      name: "Read graphics libraries",
      command: () => renderCommands.describeLibraries(),
      failure: "Could not read the graphics libraries",
    });
  }

  /**
   * Runs a read unless its answer is already kept. A failure is only a warning.
   */
  private *readOnce<T>(operation: CommandOperation<T>, report: ICommandReport<T>): TFlow {
    if (operation.value === null) {
      yield* operation.run({ ...report, failureSeverity: ENotificationSeverity.WARNING });
    }
  }
}
