import { runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { DialogDescriptor, DialogProjectDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { Nullable } from "@xrf/types";

import { mockCommandAnswer } from "@/core/operations/fixtures/command-operation.mocks";
import { mockHeldSessionRoot } from "@/core/session/fixtures/session-root.mocks";
import { DialogViewService } from "@/tools/dialogs-editor/services/dialog-view";
import { DialogsService } from "@/tools/dialogs-editor/services/dialogs";

/**
 * Gamedata project of one file with one dialog, and text in two languages.
 */
export const MOCK_DIALOGS_PROJECT: DialogProjectDescriptor = {
  mode: "gamedata",
  roots: { asset: null, roots: [{ mode: "auto", path: "C:\\game" }] },
  dialogsPrefix: "configs\\gameplay",
  translationsPrefix: "configs\\text",
  isEditable: true,
  languages: ["eng", "rus"],
  textKeys: 24802,
  files: {
    "configs\\gameplay\\dialogs.xml": {
      physicalPath: "C:/game/configs/gameplay/dialogs.xml",
      isEditable: true,
      encoding: "windows-1251",
      dialogs: [{ id: "trader", phrases: 3, priority: null }],
    },
  },
  findings: [],
};

/**
 * Dialog of that project, read in English.
 */
export const MOCK_DIALOG: DialogDescriptor = {
  logicalPath: "configs\\gameplay\\dialogs.xml",
  id: "trader",
  priority: null,
  elements: [],
  language: "eng",
  phrases: [
    {
      id: "0",
      textKey: "trader_hello",
      text: "Hello, stalker",
      isFinal: false,
      isInPhraseList: true,
      next: ["1"],
      elements: [],
    },
  ],
};

/**
 * Opens the mocked project and shows a dialog in it with one node inspected, for a test whose setup cannot wait for
 * reads.
 *
 * @param dialogsService - Service that receives the project.
 * @param viewService - Service that shows the dialog.
 * @param dialog - Dialog the read answered with, or null for an empty answer.
 * @param nodeId - Inspected node, or null for none.
 */
export function mockShownDialog(
  dialogsService: DialogsService,
  viewService: DialogViewService,
  dialog: Nullable<DialogDescriptor>,
  nodeId: Nullable<string>
): void {
  const sessionId: string = "fixture-session";

  mockHeldSessionRoot(dialogsService.project, { revision: 0, sessionId, value: MOCK_DIALOGS_PROJECT });
  mockCommandAnswer(viewService["read"], AsyncState.ready(dialog));

  runInAction(() => {
    viewService["readFor"] = sessionId;
    viewService["view"] = {
      inspectedNodeId: nodeId,
      language: null,
      selection: dialog ? { id: dialog.id, logicalPath: dialog.logicalPath } : null,
      sessionId,
    };
  });
}
