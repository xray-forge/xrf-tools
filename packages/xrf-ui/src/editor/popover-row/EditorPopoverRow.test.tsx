import { describe, expect, it } from "@jest/globals";

import { renderWithTheme } from "#/testing/render";

import { EditorPopoverRow, IEditorPopoverRowProps } from "./EditorPopoverRow";

const NARROW_STACK: string = "@max-row/section:flex-col";

function renderRow(props: Partial<IEditorPopoverRowProps> = {}): HTMLElement {
  return renderWithTheme(
    <EditorPopoverRow label={"Pitch"} {...props}>
      {(control) => <input {...control} />}
    </EditorPopoverRow>
  ).getByTestId("editor-popover-row");
}

describe("EditorPopoverRow", () => {
  it("puts the control under its label in a narrow section", () => {
    expect(renderRow()).toHaveClass("items-center", NARROW_STACK);
  });

  it("keeps a control that needs no width beside its label", () => {
    expect(renderRow({ isInline: true })).not.toHaveClass(NARROW_STACK);
  });

  it("stacks at any width where it is asked to", () => {
    expect(renderRow({ isStacked: true })).toHaveClass("flex-col");
  });
});
