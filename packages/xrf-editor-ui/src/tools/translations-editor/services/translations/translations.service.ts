import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { translationsCommands } from "@xrf/ipc/commands/translations";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { TranslationProjectDescriptor, TranslationProjectMode } from "@xrf/ipc/types/xrf-translation";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { describeRoots } from "@/core/assets/lib/roots";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/** The open translations project: how it is opened, followed through commits and closed, and what it can hold. */
@Injectable()
export class TranslationsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The open project; a save elsewhere that derives it anew is read again. */
  public readonly project: SessionRootResource<TranslationProjectDescriptor> = new SessionRootResource(this.log, {
    subject: "translations project",
    close: translationsCommands.closeProject,
    restore: translationsCommands.restoreProject,
    follow: {
      reread: translationsCommands.restoreProject,
      staleNotice: "Could not read the changed translations project again",
    },
  });

  /** Whether a change moved the open project past what is shown, which is being read again. */
  @Computed()
  public get isStale(): boolean {
    return this.project.isStale;
  }

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.project.restore());
  }

  /**
   * Reports the layout a directory looks like, so the open form can preselect it.
   */
  public async detectMode(roots: XrayRoots): Promise<Nullable<TranslationProjectMode>> {
    try {
      return await translationsCommands.detectMode(roots);
    } catch (error) {
      this.log.warn("Could not detect translations layout:", error);

      return null;
    }
  }

  /** Report the first character a language cannot hold, or `null` when the value is writable. */
  public async validateText(language: string, text: string): Promise<Nullable<string>> {
    const sessionId: Nullable<SessionId> = this.project.sessionId;

    if (!sessionId) {
      return null;
    }

    try {
      return await translationsCommands.validateText(sessionId, language, text);
    } catch (error) {
      this.log.warn("Could not validate translation text:", error);

      return null;
    }
  }

  /**
   * @param roots - Roots the project is read from.
   * @param mode - The layout they hold.
   * @param prefix - Logical subtree holding the translations, or null for the layout's own.
   * @returns Whether the project opened.
   */
  @BoundAction()
  public open(roots: XrayRoots, mode: TranslationProjectMode, prefix: Nullable<string> = null): Promise<boolean> {
    return flowResult(
      this.project.open(describeRoots(roots), (sessionId: SessionId) =>
        translationsCommands.openProject({ sessionId, roots, mode, prefix })
      )
    );
  }

  /** Lets the project go; a failed close keeps it, and the edits over it, for a retry. */
  @BoundAction()
  public async close(): Promise<void> {
    await flowResult(this.project.close());
  }
}
