import { describe, expect, it } from "@jest/globals";
import { act, fireEvent } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { ReactElement } from "react";

import { ActiveDocumentService, useEditSeal } from "@/core/editing";
import { IMockEditedDocument, IMockSource, mockEditedDocument } from "@/core/editing/fixtures/edited-document.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

function Controls({ document, part }: IMockEditedDocument): ReactElement {
  function set(values: Partial<IMockSource>): void {
    document.edit("Set", () => part.change(values));
  }

  useEditSeal();

  return (
    <>
      <EditorPopoverSliderRow
        label={"Turn"}
        min={0}
        max={100}
        step={1}
        value={part.get("x")}
        format={String}
        onChange={(x) => set({ x })}
      />
      <input
        aria-label={"check"}
        type={"checkbox"}
        checked={part.get("y") === 1}
        onChange={(event) => set({ y: event.target.checked ? 1 : 0 })}
      />
      <input
        aria-label={"name"}
        value={part.get("name") ?? ""}
        onChange={(event) => set({ name: event.target.value })}
      />
    </>
  );
}

function renderControls() {
  const container: Container = mockContainer();
  const mocked: IMockEditedDocument = mockEditedDocument();

  container.get(ActiveDocumentService).publish(mocked.document);

  return { ...mocked, ...renderWithProviders(<Controls {...mocked} />, { container }) };
}

// jsdom's pointer events hold no coordinates; a mouse event of the same name does.
function firePointer(target: Element, type: string, clientX: number): void {
  fireEvent(
    target,
    new MouseEvent(type, { bubbles: true, button: 0, buttons: 1, cancelable: true, clientX, clientY: 5 })
  );
}

describe("useEditSeal", () => {
  it("makes one step of a slider's drag, the value it sends as it is let go included", () => {
    const { document: edited, part, container } = renderControls();
    const slider: HTMLElement = container.querySelector(".MuiSlider-root") as HTMLElement;

    slider.getBoundingClientRect = () => ({ bottom: 10, height: 10, left: 0, top: 0, width: 100 }) as DOMRect;

    // Told at most once an interval, so the last value of each drag is sent by letting go.
    for (const start of [10, 60]) {
      firePointer(slider, "pointerdown", start);
      firePointer(document.body, "pointermove", start + 10);
      firePointer(document.body, "pointermove", start + 20);
      firePointer(document.body, "pointerup", start + 20);

      expect(part.get("x")).toBe(start + 20);
    }

    act(() => edited.history.undo());

    expect(part.get("x")).toBe(30);

    act(() => edited.history.undo());

    expect(part.get("x")).toBe(0);
  });

  it("makes a step of each press on a checkbox, from the keyboard too", async () => {
    const { document: edited, part, getByLabelText } = renderControls();

    getByLabelText("check").focus();
    await userEvent.keyboard("  ");

    expect(part.get("y")).toBe(0);

    act(() => edited.history.undo());

    expect(part.get("y")).toBe(1);
  });

  it("makes one step of what is typed, until Enter or a blur", async () => {
    const { document: edited, part, getByLabelText } = renderControls();

    await userEvent.type(getByLabelText("name"), "ab{Enter}cd");
    await userEvent.tab();
    await userEvent.type(getByLabelText("name"), "ef");

    for (const expected of ["abcd", "ab", undefined]) {
      act(() => edited.history.undo());

      expect(part.get("name")).toBe(expected);
    }
  });
});
