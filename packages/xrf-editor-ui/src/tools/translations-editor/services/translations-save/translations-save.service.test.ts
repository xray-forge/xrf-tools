import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { ETranslationsCommand } from "@xrf/ipc/commands/translations";
import { IpcCommandAnswer, mockInvoke, resetMockInvoke } from "@xrf/ipc/testing";
import { ETranslationSaveOutcome } from "@xrf/ipc/types/xrf-editor-translations";
import { TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";

import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import {
  MOCK_TRANSLATION_FILE,
  MOCK_TRANSLATION_ID,
  MOCK_TRANSLATION_LANGUAGE,
  mockTranslationProject,
  mockTranslationsEditor,
} from "@/tools/translations-editor/fixtures/translations.mocks";
import { ITranslationCell } from "@/tools/translations-editor/lib/translation-cell";

const OTHER_FILE: string = "st_other.json";

const CELL: ITranslationCell = {
  file: MOCK_TRANSLATION_FILE,
  language: MOCK_TRANSLATION_LANGUAGE,
  id: MOCK_TRANSLATION_ID,
};
const OTHER_CELL: ITranslationCell = { ...CELL, file: OTHER_FILE };

/** A project of two files whose one entry reads `value`. */
function createProject(value: string, isEditable: boolean = true): TranslationProjectDescriptor {
  return {
    ...mockTranslationProject({
      [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { eng: value } },
      [OTHER_FILE]: { [MOCK_TRANSLATION_ID]: { eng: value } },
    }),
    isEditable,
  };
}

/** A save that writes what it is given and answers the project as it reads after. */
function saveAnswering(project: TranslationProjectDescriptor): IpcCommandAnswer<ETranslationsCommand.SAVE> {
  return (args?: Record<string, unknown>) => ({
    kind: ETranslationSaveOutcome.SAVED,
    project: mockSessionSnapshot(project, args?.sessionId as string, 1),
  });
}

describe("TranslationsSaveService", () => {
  beforeEach(() => resetMockInvoke());

  it("writes every changed file in one save, as lines where the files hold lines", async () => {
    const project: TranslationProjectDescriptor = mockTranslationProject({
      [MOCK_TRANSLATION_FILE]: { lines: { eng: ["first", "second"] }, blank: { eng: "text" } },
      [OTHER_FILE]: { [MOCK_TRANSLATION_ID]: { eng: "other" } },
    });
    const { document, save } = await mockTranslationsEditor(project, {
      [ETranslationsCommand.SAVE]: saveAnswering(project),
    });

    expect(document.getText({ ...CELL, id: "lines" })).toBe("first\\nsecond");

    document.edit({ ...CELL, id: "lines" }, "new\\ntext");
    document.edit({ ...CELL, id: "blank" }, "");
    document.edit({ ...CELL, id: "absent" }, "added");
    document.edit(OTHER_CELL, "changed");

    expect(document.changedFiles).toEqual([MOCK_TRANSLATION_FILE, OTHER_FILE]);
    expect(await save.save()).toBe(true);
    expect(mockInvoke).toHaveBeenLastCalledWith(ETranslationsCommand.SAVE, {
      sessionId: expect.any(String),
      edits: {
        [MOCK_TRANSLATION_FILE]: {
          eng: [
            { kind: "set", id: "lines", value: ["new", "text"] },
            { kind: "set", id: "blank", value: "" },
            { kind: "set", id: "absent", value: "added" },
          ],
        },
        [OTHER_FILE]: { eng: [{ kind: "set", id: MOCK_TRANSLATION_ID, value: "changed" }] },
      },
    });
  });

  it("undoes past a save to unsaved, and writes back what the files held before, an added entry removed", async () => {
    const { document, save } = await mockTranslationsEditor(createProject("opened"), {
      [ETranslationsCommand.SAVE]: saveAnswering(
        mockTranslationProject({
          [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { eng: "opened" }, added: { eng: "new" } },
          [OTHER_FILE]: { [MOCK_TRANSLATION_ID]: { eng: "opened" } },
        })
      ),
    });
    const added: ITranslationCell = { ...CELL, id: "added" };

    document.edit(added, "new");

    expect(await save.save()).toBe(true);
    expect(save.published.unsavedCount).toBe(0);

    document.document.history.undo();

    expect(document.getText(added)).toBeNull();
    expect(save.published.unsavedCount).toBe(1);

    await save.save();

    expect(mockInvoke).toHaveBeenLastCalledWith(ETranslationsCommand.SAVE, {
      sessionId: expect.any(String),
      edits: { [MOCK_TRANSLATION_FILE]: { eng: [{ kind: "remove", id: "added" }] } },
    });
  });

  it.each<[string, IpcCommandAnswer<ETranslationsCommand.SAVE>]>([
    ["fails", () => Promise.reject(new Error("Translations file is no longer in the mounted roots"))],
    ["comes back stale", () => ({ kind: ETranslationSaveOutcome.STALE })],
  ])("keeps every edit and step where the save %s", async (_, answer) => {
    const write = jest.fn(answer);
    const { document, save } = await mockTranslationsEditor(createProject("opened"), {
      [ETranslationsCommand.SAVE]: write,
    });

    document.edit(CELL, "edited");
    document.edit(OTHER_CELL, "edited");

    expect(await save.save()).toBe(false);
    expect(write).toHaveBeenCalledTimes(1);
    expect(document.changedFiles).toEqual([MOCK_TRANSLATION_FILE, OTHER_FILE]);
    expect(document.document.history.undoLabel).toBe("Edit st_test");
    expect(save.published.isSaving).toBe(false);
  });

  it("offers no save of a project served out of an archive", async () => {
    const { document, save } = await mockTranslationsEditor(createProject("opened", false));

    document.edit(CELL, "edited");

    expect(save.published.canSave).toBe(false);
    expect(await save.save()).toBe(false);
  });
});
