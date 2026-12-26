import { Container } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { ETranslationsCommand } from "@xrf/ipc/commands/translations";
import { IpcCommandMocks, mockIpcCommands } from "@xrf/ipc/testing";
import { TranslationProjectDescriptor, TranslationVariant } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { flush } from "@/fixtures/utils/promise";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";
import { TranslationsSaveService } from "@/tools/translations-editor/services/translations-save";
import { TranslationsTableService } from "@/tools/translations-editor/services/translations-table";

/**
 * File, entry and language of most mocked projects.
 */
export const MOCK_TRANSLATION_FILE: string = "st_test.json";
export const MOCK_TRANSLATION_ID: string = "st_test";
export const MOCK_TRANSLATION_LANGUAGE: string = "eng";

export const MOCK_TRANSLATION_ROOT: string = "C:\\project";

/**
 * Entries of a file: the text of each by language.
 */
export type TMockTranslationEntries = Record<string, Record<string, Nullable<TranslationVariant>>>;

/**
 * Creates a source project whose only listed language is English.
 *
 * @param files - Entries of each file; by default one file with one English entry reading `opened`.
 * @param root - Root the project is read from.
 * @returns The project.
 */
export function mockTranslationProject(
  files: Record<string, TMockTranslationEntries> = {
    [MOCK_TRANSLATION_FILE]: { [MOCK_TRANSLATION_ID]: { [MOCK_TRANSLATION_LANGUAGE]: "opened" } },
  },
  root: string = MOCK_TRANSLATION_ROOT
): TranslationProjectDescriptor {
  return {
    mode: "source",
    roots: createRoots([root]),
    prefix: "translations",
    languages: [MOCK_TRANSLATION_LANGUAGE],
    encodings: { [MOCK_TRANSLATION_LANGUAGE]: "windows-1251" },
    isEditable: true,
    files: Object.fromEntries(
      Object.entries(files).map(([file, entries]) => [
        file,
        {
          sources: {
            [MOCK_TRANSLATION_LANGUAGE]: { logicalPath: `translations\\${file}`, physicalPath: `${root}\\${file}` },
          },
          entries,
        },
      ])
    ),
    findings: [],
  };
}

export interface IMockTranslationsEditor {
  container: Container;
  translations: TranslationsService;
  document: TranslationsDocumentService;
  save: TranslationsSaveService;
  table: TranslationsTableService;
  /** Session the project was opened in. */
  sessionId: string;
}

/**
 * Provisions the editor's services, as its tool does, and opens a project.
 *
 * @param project - Project the open command answers with.
 * @param responses - Answers of further commands.
 * @returns The services, with the project open.
 */
export async function mockTranslationsEditor(
  project: TranslationProjectDescriptor = mockTranslationProject(),
  responses: IpcCommandMocks = {}
): Promise<IMockTranslationsEditor> {
  const container: Container = mockContainer([
    TranslationsService,
    TranslationsDocumentService,
    TranslationsSaveService,
    TranslationsTableService,
  ]);
  const translations: TranslationsService = container.get(TranslationsService);
  let sessionId: string = "";

  mockIpcCommands({
    [ETranslationsCommand.RESTORE_PROJECT]: null,
    [ETranslationsCommand.OPEN_PROJECT]: mockSessionResponse((args?: Record<string, unknown>) => {
      sessionId = (args?.request as { sessionId: string }).sessionId;

      return project;
    }),
    ...responses,
  });

  container.provision();
  await flush();
  await flowResult(translations.open(createRoots([MOCK_TRANSLATION_ROOT]), "source"));

  return {
    container,
    translations,
    document: container.get(TranslationsDocumentService),
    save: container.get(TranslationsSaveService),
    table: container.get(TranslationsTableService),
    sessionId,
  };
}
