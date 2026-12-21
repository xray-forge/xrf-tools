import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container, EventBus, WireEvent } from "@wirestate/core";
import { ETranslationsCommand } from "@xrf/ipc/commands/translations";
import { SESSION_CHANGE_EVENT } from "@xrf/ipc/session";
import { mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { SessionChange } from "@xrf/ipc/types/xrf-editor-core";
import { ETranslationSaveOutcome } from "@xrf/ipc/types/xrf-editor-translations";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";

import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { flush } from "@/fixtures/utils/promise";
import {
  MOCK_TRANSLATION_FILE,
  MOCK_TRANSLATION_ID,
  MOCK_TRANSLATION_LANGUAGE,
  mockTranslationProject,
  mockTranslationsEditor,
} from "@/tools/translations-editor/fixtures/translations.mocks";
import { ITranslationCell } from "@/tools/translations-editor/lib/translation-cell";

const GET_PROJECT: string = ETranslationsCommand.RESTORE_PROJECT;

const CELL: ITranslationCell = {
  file: MOCK_TRANSLATION_FILE,
  language: MOCK_TRANSLATION_LANGUAGE,
  id: MOCK_TRANSLATION_ID,
};

function createProject(value: string): TranslationProjectDescriptor {
  return mockTranslationProject({
    [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { [MOCK_TRANSLATION_LANGUAGE]: value } },
  });
}

function countReads(): number {
  return mockInvoke.mock.calls.filter(([name]) => name === GET_PROJECT).length;
}

function notify(container: Container, change: SessionChange): void {
  container.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, change);
}

function derived(sessionId: string, revision: number): SessionChange {
  return { sessionId, revision, root: { kind: "derived" }, staleParts: [], isViewRenewed: true };
}

describe("TranslationsDocumentService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("reads the project again once a change derives it, keeping an edit over a cell nobody else touched", async () => {
    const { container, document, sessionId, translations } = await mockTranslationsEditor(
      mockTranslationProject({
        [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { eng: "opened" }, st_other: { eng: "other" } },
      })
    );
    const before: number = countReads();
    const other: ITranslationCell = { ...CELL, id: "st_other" };

    document.edit(other, "mine");
    mockIpcCommands({
      [GET_PROJECT]: mockSessionSnapshot(
        mockTranslationProject({
          [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { eng: "saved elsewhere" }, st_other: { eng: "other" } },
        }),
        sessionId,
        1
      ),
    });
    notify(container, derived(sessionId, 1));
    await flush();

    expect(countReads() - before).toBe(1);
    expect(document.getText(CELL)).toBe("saved elsewhere");
    expect(document.getText(other)).toBe("mine");
    expect(document.document.history.undoLabel).toBe("Edit st_other");
    expect(translations.isStale).toBe(false);
  });

  it("undoes two commits to one cell one at a time", async () => {
    const { document } = await mockTranslationsEditor(createProject("opened"));

    document.edit(CELL, "first");
    document.edit(CELL, "second");
    document.document.history.undo();

    expect(document.getText(CELL)).toBe("first");

    document.document.history.undo();

    expect(document.getText(CELL)).toBe("opened");
  });

  it("reads nothing again for a change to another session, or one that kept the project", async () => {
    const { container, document, sessionId, translations } = await mockTranslationsEditor(createProject("opened"));
    const before: number = countReads();

    notify(container, derived("another", 1));
    notify(container, { sessionId, revision: 1, root: { kind: "kept" }, staleParts: [], isViewRenewed: false });
    await flush();

    expect(countReads()).toBe(before);
    expect(document.getText(CELL)).toBe("opened");
    expect(translations.isStale).toBe(false);
  });

  it("drops a read answering an older revision than the one shown", async () => {
    const { container, document, sessionId, translations } = await mockTranslationsEditor(createProject("opened"));
    const reads: Array<(snapshot: SessionSnapshot<TranslationProjectDescriptor>) => void> = [];

    mockIpcCommands({ [GET_PROJECT]: () => new Promise((resolve) => reads.push(resolve)) });

    notify(container, derived(sessionId, 1));
    notify(container, derived(sessionId, 2));
    await flush();

    expect(reads).toHaveLength(2);
    expect(translations.isStale).toBe(true);

    reads[1](mockSessionSnapshot(createProject("second"), sessionId, 2));
    await flush();
    reads[0](mockSessionSnapshot(createProject("first"), sessionId, 1));
    await flush();

    expect(document.getText(CELL)).toBe("second");
    expect(translations.isStale).toBe(false);
  });

  it("reads nothing again for the change its own save made", async () => {
    const { container, document, save, sessionId } = await mockTranslationsEditor(createProject("opened"), {
      [ETranslationsCommand.SAVE]: (args?: Record<string, unknown>) => ({
        kind: ETranslationSaveOutcome.SAVED,
        project: mockSessionSnapshot(createProject("saved"), args?.sessionId as string, 1),
      }),
    });
    const before: number = countReads();

    document.edit(CELL, "saved");

    expect(await save.save()).toBe(true);

    notify(container, derived(sessionId, 1));
    await flush();

    expect(countReads()).toBe(before);
    expect(document.getText(CELL)).toBe("saved");
  });

  it("keeps the project shown where it could not be derived again, and says why", async () => {
    const { container, document, sessionId } = await mockTranslationsEditor(createProject("opened"));
    const notices: Array<INotificationPayload> = [];

    container
      .get(EventBus)
      .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
        notices.push(event.payload as INotificationPayload)
      );

    notify(container, {
      sessionId,
      revision: 0,
      root: { kind: "failed", reason: "st_test.json: bad JSON" },
      staleParts: [],
      isViewRenewed: false,
    });
    await flush();

    expect(document.getText(CELL)).toBe("opened");
    expect(notices).toEqual([
      expect.objectContaining({ details: "st_test.json: bad JSON", severity: ENotificationSeverity.WARNING }),
    ]);
  });
});
