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

/**
 * Service that opens, follows and closes the translations project, and validates texts for its languages.
 */
@Injectable()
export class TranslationsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Open project, read again when a save made elsewhere changes it. */
  public readonly project: SessionRootResource<TranslationProjectDescriptor> = new SessionRootResource(this.log, {
    subject: "translations project",
    close: translationsCommands.closeProject,
    restore: translationsCommands.restoreProject,
    follow: {
      reread: translationsCommands.restoreProject,
      staleNotice: "Could not read the changed translations project again",
    },
  });

  /**
   * Whether the open project has changed since it was read and is being read again.
   */
  @Computed()
  public get isStale(): boolean {
    return this.project.isStale;
  }

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.project.restore());
  }

  /**
   * Detects the layout of the roots, so the open form can preselect it; null when it is unknown or detection fails.
   */
  public async detectMode(roots: XrayRoots): Promise<Nullable<TranslationProjectMode>> {
    try {
      return await translationsCommands.detectMode(roots);
    } catch (error) {
      this.log.warn("Could not detect translations layout:", error);

      return null;
    }
  }

  /**
   * Returns an error for the first character the language cannot hold, or null when the text is writable.
   *
   * A failed validation also returns null, so it never blocks an edit.
   */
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
   * Opens a translations project.
   *
   * @param roots - Roots to read the project from.
   * @param mode - Layout of the roots.
   * @param prefix - Logical subtree holding the translations, or null for the layout's default.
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

  /**
   * Closes the project. When that fails, the project and its edits stay, so it can be tried again.
   */
  @BoundAction()
  public async close(): Promise<void> {
    await flowResult(this.project.close());
  }
}
