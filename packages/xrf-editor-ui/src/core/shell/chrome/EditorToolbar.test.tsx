import { describe, expect, it, jest } from "@jest/globals";
import { act } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Nullable } from "@xrf/types";
import { IconButton } from "@xrf/ui/button";
import { RefreshIcon } from "@xrf/ui/icons/refresh";
import { ReactElement } from "react";

import { IToolDocument } from "@/core/editing";
import { mockEditedDocument } from "@/core/editing/fixtures/edited-document.mocks";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useToolDocument } from "@/core/shell/lifecycle";
import { renderWithProviders } from "@/fixtures/utils/render";

function Publisher({ document }: { document: IToolDocument }): ReactElement {
  useToolDocument(document);

  return <></>;
}

describe("EditorToolbar", () => {
  it("resolves its title from the route rather than a caller supplied string", () => {
    const { getByText } = renderWithProviders(<EditorToolbar />, { route: "/xray-spawn-editor/alife" });

    expect(getByText("X-Ray spawn editor")).toBeInTheDocument();
  });

  it("names every tool the way the roster does, including nested routes", () => {
    const cases: Array<[string, string]> = [
      ["/archives-explorer", "Archives explorer"],
      ["/archives-unpacker", "Archives unpacker"],
      ["/sprite-equipment-editor", "Sprite equipment editor"],
      ["/xray-visuals-explorer", "X-Ray visuals explorer"],
      ["/translations-editor", "Translations editor"],
    ];

    for (const [route, expected] of cases) {
      const { getByText, unmount } = renderWithProviders(<EditorToolbar />, { route });

      expect(getByText(expected)).toBeInTheDocument();

      // Renders share `document.body`, so each case is torn down before the next one asserts.
      unmount();
    }
  });

  it("names nothing and offers nothing to follow on a route owned by nothing", () => {
    const { queryByRole } = renderWithProviders(<EditorToolbar />, { route: "/nonsense" });

    // The breadcrumb closes only what is open; leaving the tool is File › Close.
    expect(queryByRole("button")).not.toBeInTheDocument();
  });

  it("leaves the tool segment inert when nothing is open", () => {
    const { getByText, queryByRole } = renderWithProviders(<EditorToolbar />, { route: "/xray-spawn-editor" });

    // A clickable segment means there is something to close.
    expect(getByText("X-Ray spawn editor")).toBeInTheDocument();
    expect(queryByRole("button", { name: "Back to X-Ray spawn editor" })).not.toBeInTheDocument();
  });

  it("closes through the tool segment rather than through a button of its own", async () => {
    const onBack = jest.fn();

    const { getByLabelText } = renderWithProviders(<EditorToolbar onBack={onBack} />, { route: "/xray-spawn-editor" });

    await userEvent.click(getByLabelText("Back to X-Ray spawn editor"));

    expect(onBack).toHaveBeenCalledTimes(1);
  });

  it("names the closing segment so its spoken name still contains what is written on it", () => {
    const { getByLabelText } = renderWithProviders(<EditorToolbar onBack={() => {}} />, {
      route: "/xray-spawn-editor",
    });

    // Voice control finds a button only when its accessible name contains the visible text.
    expect(getByLabelText("Back to X-Ray spawn editor")).toHaveTextContent("X-Ray spawn editor");
  });

  it("divides its controls from the window's, and only when it has some", () => {
    const bare = renderWithProviders(<EditorToolbar />, { route: "/characters-explorer" });

    // Without actions the separator would divide nothing.
    expect(bare.queryByTestId("editor-toolbar-separator")).not.toBeInTheDocument();

    bare.unmount();

    const acting = renderWithProviders(<EditorToolbar actions={<button>refresh</button>} />, {
      route: "/characters-explorer",
    });

    expect(acting.getByTestId("editor-toolbar-separator")).toBeInTheDocument();
  });

  it("leaves help to the rail, so a tool with no actions of its own draws no group at all", () => {
    const { queryByLabelText, queryByTestId } = renderWithProviders(<EditorToolbar />, {
      route: "/archives-explorer",
    });

    expect(queryByLabelText("Help")).not.toBeInTheDocument();
    expect(queryByTestId("editor-toolbar-actions")).not.toBeInTheDocument();
    expect(queryByTestId("editor-toolbar-separator")).not.toBeInTheDocument();
  });

  it("sizes its controls against the caption rather than a toolbar that no longer exists", () => {
    const { getByLabelText } = renderWithProviders(
      <EditorToolbar
        actions={
          <IconButton aria-label={"Refresh"}>
            <RefreshIcon />
          </IconButton>
        }
      />,
      { route: "/xray-spawn-editor" }
    );

    expect(getComputedStyle(getByLabelText("Refresh")).height).toBe("24px");
  });

  it("sets the path smaller than the names it follows", () => {
    const { getByText } = renderWithProviders(<EditorToolbar subtitle={"C:\\game\\all.spawn"} />, {
      route: "/xray-spawn-editor",
    });

    const path: number = Number.parseFloat(getComputedStyle(getByText("C:\\game\\all.spawn")).fontSize);
    const name: number = Number.parseFloat(getComputedStyle(getByText("X-Ray spawn editor")).fontSize);

    // A path is context, not a heading, so it is smaller than the tool's name.
    expect(path).toBeLessThan(name);
  });

  it("renders the open document as the last breadcrumb segment", () => {
    const { getByText } = renderWithProviders(<EditorToolbar subtitle={"C:\\game\\all.spawn"} />, {
      route: "/xray-spawn-editor",
    });

    expect(getByText("C:\\game\\all.spawn")).toBeInTheDocument();
    expect(getByText("X-Ray spawn editor")).toBeInTheDocument();
  });

  it("draws undo and redo for an open document, naming the step and the chord", async () => {
    const { document, part, tool } = mockEditedDocument();

    function renderContent(opened: Nullable<IToolDocument>): ReactElement {
      return (
        <>
          <EditorToolbar />
          {opened ? <Publisher document={opened} /> : null}
        </>
      );
    }

    const { getByRole, queryByRole, getByTestId, queryByTestId, rerender } = renderWithProviders(renderContent(tool), {
      route: "/xray-spawn-editor",
    });

    expect(getByTestId("editor-toolbar-separator")).toBeInTheDocument();
    expect(getByRole("button", { name: "Undo" })).toBeDisabled();

    act(() => document.edit("Move wpn_ak74", () => part.change({ x: 1 })));

    expect(getByRole("button", { name: "Undo" })).toHaveAccessibleDescription("Undo Move wpn_ak74 (Ctrl + Z)");

    await userEvent.click(getByRole("button", { name: "Undo" }));

    expect(part.get("x")).toBe(0);
    expect(getByRole("button", { name: "Undo" })).toBeDisabled();
    expect(getByRole("button", { name: "Redo" })).toHaveAccessibleDescription("Redo Move wpn_ak74 (Ctrl + Shift + Z)");

    await userEvent.click(getByRole("button", { name: "Redo" }));

    expect(part.get("x")).toBe(1);

    rerender(renderContent(null));

    expect(queryByRole("button", { name: "Undo" })).not.toBeInTheDocument();
    expect(queryByTestId("editor-toolbar-separator")).not.toBeInTheDocument();
  });
});
