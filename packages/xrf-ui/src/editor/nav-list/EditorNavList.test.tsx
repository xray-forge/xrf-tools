import { describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";

import { listItemButtonClasses } from "#/list";
import { renderWithTheme } from "#/testing/render";

import { EditorNavList } from "./EditorNavList";

describe("EditorNavList", () => {
  it("lists sections and actions together", () => {
    const { getByText } = renderWithTheme(
      <EditorNavList sections={[{ label: "Header" }, { label: "Alife" }]} actions={[{ label: "Save" }]} />
    );

    expect(getByText("Header")).toBeInTheDocument();
    expect(getByText("Alife")).toBeInTheDocument();
    expect(getByText("Save")).toBeInTheDocument();
  });

  it("invokes the item that was clicked", async () => {
    const onHeader = jest.fn();
    const onAlife = jest.fn();

    const { getByText } = renderWithTheme(
      <EditorNavList
        sections={[
          { label: "Header", onClick: onHeader },
          { label: "Alife", onClick: onAlife },
        ]}
      />
    );

    await userEvent.click(getByText("Alife"));

    expect(onAlife).toHaveBeenCalledTimes(1);
    expect(onHeader).not.toHaveBeenCalled();
  });

  it("marks the selected section so the menu shows where you are", () => {
    const { getByText } = renderWithTheme(
      <EditorNavList sections={[{ label: "Header", isSelected: true }, { label: "Alife" }]} />
    );

    expect(getByText("Header").closest("[role='button']")).toHaveClass(listItemButtonClasses.selected);
    expect(getByText("Alife").closest("[role='button']")).not.toHaveClass(listItemButtonClasses.selected);
  });

  it("makes a disabled action unclickable rather than merely ignoring the click", () => {
    const { getByText } = renderWithTheme(
      <EditorNavList actions={[{ label: "Save", isDisabled: true, onClick: jest.fn() }]} />
    );

    const action: Element = getByText("Save").closest("[role='button']")!;

    // Asserted rather than clicked on purpose: the element carries `pointer-events: none`, so
    // `userEvent` refuses to click it at all - which is the behaviour being checked.
    expect(action).toHaveClass(listItemButtonClasses.disabled);
    expect(action).toHaveAttribute("aria-disabled", "true");
  });

  it("renders arbitrary content in place of a section list", () => {
    const { getByText, queryByRole } = renderWithTheme(
      <EditorNavList>
        <div>tree goes here</div>
      </EditorNavList>
    );

    expect(getByText("tree goes here")).toBeInTheDocument();
    expect(queryByRole("button")).not.toBeInTheDocument();
  });

  it("keeps the header and the actions outside the scrolling middle", () => {
    const { getByText } = renderWithTheme(
      <EditorNavList header={<div>search</div>} sections={[{ label: "Header" }]} actions={[{ label: "Save" }]} />
    );

    const scrolling: Element = getByText("Header").closest("ul")!.parentElement!;

    expect(getComputedStyle(scrolling).overflowY).toBe("auto");
    expect(scrolling).not.toContainElement(getByText("search"));
    expect(scrolling).not.toContainElement(getByText("Save"));
  });
});
