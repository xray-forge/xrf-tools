import { beforeEach, describe, expect, it } from "@jest/globals";
import { RenderResult } from "@testing-library/react";
import { EDialogsCommand } from "@xrf/ipc/commands/dialogs";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { DialogDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { Nullable } from "@xrf/types";

import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockShownDialog } from "@/tools/dialogs-editor/fixtures/dialogs.mocks";
import { DIALOG_NODE_ID } from "@/tools/dialogs-editor/lib";
import { DialogViewService } from "@/tools/dialogs-editor/services/dialog-view";
import { DialogsService } from "@/tools/dialogs-editor/services/dialogs";

import { DialogInspectorPanel } from "./DialogInspectorPanel";

const DIALOG: DialogDescriptor = {
  logicalPath: "configs\\gameplay\\dialogs.xml",
  id: "trader",
  priority: -5,
  elements: [{ name: "precondition", kind: "precondition", value: "xr_conditions.actor_has_pda" }],
  language: "eng",
  phrases: [
    {
      id: "0",
      textKey: "trader_hello",
      text: "Hello, stalker",
      isFinal: true,
      isInPhraseList: true,
      next: ["1"],
      elements: [
        { name: "text", kind: "text", value: "trader_hello" },
        { name: "next", kind: "next", value: "1" },
        { name: "has_info", kind: "hasInfo", value: "met" },
        { name: "has_info", kind: "hasInfo", value: "armed" },
      ],
    },
    { id: "1", textKey: "trader_bye", text: null, isFinal: false, isInPhraseList: true, next: [], elements: [] },
  ],
};

function renderPanel(nodeId: Nullable<string>, dialog: Nullable<DialogDescriptor> = DIALOG): RenderResult {
  const container = mockContainer([DialogsService, DialogViewService]);

  mockShownDialog(container.get(DialogsService), container.get(DialogViewService), dialog, nodeId);

  return renderWithProviders(<DialogInspectorPanel />, { container });
}

describe("DialogInspectorPanel", () => {
  beforeEach(() => {
    mockIpcCommands({ [EDialogsCommand.RESTORE_PROJECT]: mockSessionResponse(null) });
  });

  it("invites a selection when nothing on the canvas is picked", () => {
    const { getByText } = renderPanel(null);

    expect(getByText("Nothing selected")).toBeInTheDocument();
  });

  it("leads with the line rather than with the phrases already on the canvas", () => {
    const { getAllByText, getByText, queryByText } = renderPanel("0");

    expect(getByText("Hello, stalker")).toBeInTheDocument();
    // The key identifies the text in the files, and it is shown only once.
    expect(getAllByText("trader_hello")).toHaveLength(1);
    expect(queryByText("text")).not.toBeInTheDocument();
    // The canvas draws `next` as edges.
    expect(queryByText("next")).not.toBeInTheDocument();
  });

  it("keeps a repeated element as repeated rows", () => {
    // Two info gates are two conditions, so each has its own row.
    const { getAllByText } = renderPanel("0");

    expect(getAllByText("has_info")).toHaveLength(2);
  });

  it("marks a phrase whose key resolved to nothing", () => {
    const { getByText } = renderPanel("1");

    expect(getByText("untranslated")).toBeInTheDocument();
    expect(getByText("No text for this language.")).toBeInTheDocument();
  });

  it("describes the dialog itself when its root node is picked", () => {
    const { getByText } = renderPanel(DIALOG_NODE_ID);

    expect(getByText("Dialog")).toBeInTheDocument();
    expect(getByText("priority -5")).toBeInTheDocument();
    expect(getByText("precondition")).toBeInTheDocument();
    expect(getByText("Phrases").parentElement).toHaveTextContent("2");
    expect(getByText("Language").parentElement).toHaveTextContent("eng");
    expect(getByText("Conditions")).toBeInTheDocument();
  });

  it("groups elements into sections rather than one table", () => {
    const { getByText, queryByText } = renderPanel("0");

    expect(getByText("Phrase")).toBeInTheDocument();
    // The phrase has only conditions, so no other section is drawn.
    expect(getByText("Conditions")).toBeInTheDocument();
    expect(queryByText("Effects")).not.toBeInTheDocument();
    expect(queryByText("Script")).not.toBeInTheDocument();
  });

  it("says so for a phrase carrying neither a condition nor an effect", () => {
    const { getByText } = renderPanel("1");

    expect(getByText("This phrase carries no conditions or effects.")).toBeInTheDocument();
  });

  it("says a phrase offering nothing ends there, without calling it a fault", () => {
    // The engine closes the dialog at a phrase without `next`, as at one with `is_final`.
    const { getByText } = renderPanel("1");

    expect(getByText("ends here")).toBeInTheDocument();
  });

  it("uses the engine's own word where a phrase spells the ending out", () => {
    const { getByText, queryByText } = renderPanel("0");

    expect(getByText("final")).toBeInTheDocument();
    expect(queryByText("ends here")).not.toBeInTheDocument();
  });

  it("says so when the inspected phrase is no longer declared", () => {
    // A language switch reads the dialog again and keeps the selection, so the phrase can be missing from the new
    // answer.
    const { getByText } = renderPanel("gone");

    expect(getByText("Phrase is gone")).toBeInTheDocument();
  });
});
