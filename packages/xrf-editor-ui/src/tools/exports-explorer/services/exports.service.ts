import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, flowResult } from "@wirestate/mobx";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { externsCommands } from "@xrf/ipc/commands/externs";
import { requireSessionId } from "@xrf/ipc/session";
import { ExternSourceContent, ExternsProject } from "@xrf/ipc/types/xrf-externs";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { CommandOperation } from "@/core/operations/lib/command-operation";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

@Injectable()
export class ExportsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly project: SessionRootResource<ExternsProject> = new SessionRootResource(this.log, {
    subject: "exports project",
    close: externsCommands.closeProject,
    restore: externsCommands.restoreProject,
  });

  /** State of the last manifest export. */
  public readonly manifest: CommandOperation<string> = new CommandOperation(this.log);

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.project.restore());
  }

  /**
   * Reads the source that declares an extern. A failure is logged and thrown again.
   *
   * @param name - Declaration name, as the project lists it.
   * @returns The source of the declaration.
   */
  @BoundAction()
  public async readExportSource(name: string): Promise<ExternSourceContent> {
    const timer: Timer = new Timer();

    try {
      const source: ExternSourceContent = await externsCommands.getSource(
        requireSessionId(this.project.snapshot),
        name
      );

      this.log.info("Export source read:", name, "in", formatDuration(timer.elapsed()));

      return source;
    } catch (error: unknown) {
      this.log.error("Failed to read export source:", name, "after", formatDuration(timer.elapsed()), error);

      throw error;
    }
  }

  /**
   * Writes the open project's externs to a manifest file.
   *
   * @param path - File to create or replace; its extension chooses the format.
   */
  @LeadingFlow("manifest")
  public *exportManifest(path: string): TFlow {
    const project: Nullable<SessionSnapshot<ExternsProject>> = this.project.snapshot;

    if (!project) {
      return;
    }

    yield* this.manifest.run({
      name: "Export externs manifest",
      subject: path,
      command: () => externsCommands.exportManifest(project.sessionId, path).then(() => path),
      failure: "Could not export externs",
      success: () => ({ title: `Exported ${project.value.declarations.length} externs`, details: path }),
    });
  }

  @BoundAction()
  public open(path: string): Promise<boolean> {
    return flowResult(this.project.open(path, externsCommands.openProject, path));
  }

  @BoundAction()
  public refresh(): Promise<boolean> {
    const root: Nullable<string> = this.project.value?.root ?? null;

    return root ? flowResult(this.project.refresh(root, externsCommands.openProject, root)) : Promise.resolve(false);
  }

  @BoundAction()
  public async close(): Promise<void> {
    // The last export described the closed project.
    if (await flowResult(this.project.close())) {
      this.manifest.reset();
    }
  }
}
