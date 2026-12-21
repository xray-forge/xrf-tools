import { describe, expect, it } from "@jest/globals";
import { EventBus } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { ETranslationsCommand } from "@xrf/ipc/commands/translations";
import { mockIpcCommands } from "@xrf/ipc/testing";

import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity } from "@/core/notifications/lib";
import { deferred } from "@/fixtures/utils/promise";
import {
  MOCK_TRANSLATION_FILE,
  MOCK_TRANSLATION_ID,
  MOCK_TRANSLATION_LANGUAGE,
  mockTranslationsEditor,
} from "@/tools/translations-editor/fixtures/translations.mocks";
import { ITranslationCell } from "@/tools/translations-editor/lib/translation-cell";

const CELL: ITranslationCell = {
  file: MOCK_TRANSLATION_FILE,
  language: MOCK_TRANSLATION_LANGUAGE,
  id: MOCK_TRANSLATION_ID,
};

describe("TranslationsService", () => {
  it("keeps the project and edits usable after a failed close, then permits a retry", async () => {
    const { container, document, translations } = await mockTranslationsEditor();
    const notices: Array<unknown> = [];

    container.get(EventBus).subscribe(EMIT_NOTIFICATION_EVENT, (event) => notices.push(event.payload));
    mockIpcCommands({
      [ETranslationsCommand.CLOSE_PROJECT]: () => {
        throw "backend refused";
      },
    });
    document.edit(CELL, "edited");

    const previous = translations.project.value;

    await translations.close();

    expect(translations.project.value).toBe(previous);
    expect(translations.project.isLoading).toBe(false);
    expect(document.getText(CELL)).toBe("edited");
    expect(notices).toEqual([
      expect.objectContaining({
        details: "backend refused",
        severity: ENotificationSeverity.ERROR,
        title: "Could not close the translations project",
      }),
    ]);

    mockIpcCommands({});
    await translations.close();

    expect(translations.project.isLoading).toBe(false);
    expect(translations.project.error).toBeNull();
    expect(translations.project.value).toBeNull();
    expect(document.document.source).toBeNull();
    expect(document.changedFiles).toEqual([]);
  });

  it("lets the edits go only after the backend confirms the close", async () => {
    const { document, translations } = await mockTranslationsEditor();
    const answer = deferred<void>();

    mockIpcCommands({ [ETranslationsCommand.CLOSE_PROJECT]: () => answer.promise });
    document.edit(CELL, "edited");

    const closing = flowResult(translations.close());

    expect(translations.project.isLoading).toBe(true);
    expect(document.changedFiles).toEqual([MOCK_TRANSLATION_FILE]);

    answer.resolve();
    await closing;

    expect(translations.project.value).toBeNull();
    expect(document.document.unsavedCount).toBe(0);
  });
});
