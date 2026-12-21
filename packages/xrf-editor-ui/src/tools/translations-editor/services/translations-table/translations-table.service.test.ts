import { beforeEach, describe, expect, it } from "@jest/globals";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";

import {
  mockTranslationProject,
  mockTranslationsEditor,
} from "@/tools/translations-editor/fixtures/translations.mocks";

/** Two files in two languages, the first entry of each translated into both. */
function createProject(): TranslationProjectDescriptor {
  return {
    ...mockTranslationProject({
      "st_first.json": { st_a: { eng: "A", rus: "А" }, st_b: { eng: "B", rus: "Б" } },
      "st_second.json": { st_c: { eng: "C", rus: "Ц" } },
    }),
    languages: ["eng", "rus"],
  };
}

describe("TranslationsTableService", () => {
  beforeEach(() => resetMockInvoke());

  it("shows the first file and translates from the first language into the second as the project opens", async () => {
    const { table } = await mockTranslationsEditor(createProject());

    expect(table.file).toBe("st_first.json");
    expect(table.reference).toBe("eng");
    expect(table.target).toBe("rus");
    expect(table.entry).toBeNull();
  });

  it("lets the selected entry go with the file that holds it", async () => {
    const { table } = await mockTranslationsEditor(createProject());

    table.selectEntry("st_a");
    table.showFile("st_first.json");

    expect(table.entry).toBe("st_a");

    table.showFile("st_second.json");

    expect(table.entry).toBeNull();
  });

  it("shows the cell an undo or a redo changed: its file, its language as the target, and its entry", async () => {
    const { document, table } = await mockTranslationsEditor(createProject());

    document.edit({ file: "st_second.json", language: "eng", id: "st_c" }, "changed");
    table.showFile("st_first.json");
    table.setTarget("rus");
    table.selectEntry("st_a");
    document.document.history.undo();

    expect(table.file).toBe("st_second.json");
    expect(table.target).toBe("eng");
    expect(table.entry).toBe("st_c");

    table.closeFile();
    document.document.history.redo();

    expect(table.file).toBe("st_second.json");
    expect(table.entry).toBe("st_c");
  });

  it("counts each cell shown, so an entry selected already is brought into view again", async () => {
    const { document, table } = await mockTranslationsEditor(createProject());

    document.edit({ file: "st_first.json", language: "rus", id: "st_a" }, "changed");
    table.selectEntry("st_a");

    expect(table.revealed).toBe(0);

    document.document.history.undo();
    document.document.history.redo();

    expect(table.entry).toBe("st_a");
    expect(table.revealed).toBe(2);
  });
});
