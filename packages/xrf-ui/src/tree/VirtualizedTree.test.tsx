import { describe, expect, it, jest } from "@jest/globals";
import { RenderResult } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { ReactElement } from "react";

import { renderWithTheme } from "#/testing/render";

import { IPathTreeItem, parsePathTree, toDirectoryItemId, toFileItemId } from "./path-tree";
import { ITreeNode } from "./tree-node";
import { IUseTreeState, useTreeState } from "./use-tree-state";
import { VirtualizedTree } from "./VirtualizedTree";

const ICONS = { collapsed: <span>+</span>, expanded: <span>-</span>, leaf: <span>.</span> };

function getAt(...segments: Array<string>): string {
  return segments.join(LOGICAL_PATH_SEPARATOR);
}

function mockTree(): Array<IPathTreeItem<string>> {
  return parsePathTree(
    [
      { path: getAt("meshes", "ak74.ogf"), payload: "a" },
      { path: getAt("meshes", "pm.ogf"), payload: "b" },
      { path: "readme.txt", payload: "c" },
    ],
    LOGICAL_PATH_SEPARATOR
  );
}

interface IRenderOptions {
  expanded?: Array<string>;
  activeId?: string;
  onToggleExpanded?: (id: string) => void;
  onSelect?: (node: ITreeNode<string>) => void;
  onActivate?: (node: ITreeNode<string>) => void;
}

function Component({ expanded = [], activeId, onToggleExpanded, onSelect, onActivate }: IRenderOptions): ReactElement {
  const state: IUseTreeState = useTreeState({ initialExpandedIds: expanded });

  return (
    <VirtualizedTree<string>
      ariaLabel={"Visuals"}
      icons={ICONS}
      items={mockTree()}
      expandedIds={state.expandedIds}
      selectedId={state.selectedId}
      activeId={activeId}
      onSelect={(node: ITreeNode<string>) => {
        state.select(node.id);
        onSelect?.(node);
      }}
      onActivate={(node: ITreeNode<string>) => onActivate?.(node)}
      onToggleExpanded={(id: string) => {
        state.toggleExpanded(id);
        onToggleExpanded?.(id);
      }}
    />
  );
}

function render(options: IRenderOptions = {}): RenderResult {
  return renderWithTheme(<Component {...options} />);
}

describe("VirtualizedTree", () => {
  it("exposes itself as a tree of rows", () => {
    const { getAllByRole, getByRole } = render();

    expect(getByRole("tree", { name: "Visuals" })).toBeInTheDocument();
    expect(getAllByRole("treeitem")).toHaveLength(2);
  });

  it("states the depth and sibling position that a flat DOM no longer implies", () => {
    const { getAllByRole } = render({ expanded: [toDirectoryItemId("meshes")] });
    const rows: Array<HTMLElement> = getAllByRole("treeitem");

    expect(rows.map((it: HTMLElement) => it.getAttribute("aria-level"))).toEqual(["1", "2", "2", "1"]);
    expect(rows.map((it: HTMLElement) => it.getAttribute("aria-posinset"))).toEqual(["1", "1", "2", "2"]);
    expect(rows[0]).toHaveAttribute("aria-expanded", "true");
    expect(rows[1]).not.toHaveAttribute("aria-expanded");
  });

  it("selects a directory on one click without opening it", async () => {
    const onToggleExpanded = jest.fn();
    const onActivate = jest.fn();
    const onSelect = jest.fn();
    const { getAllByRole, getByText } = render({ onToggleExpanded, onActivate, onSelect });

    await userEvent.click(getByText("meshes"));

    expect(onSelect).toHaveBeenCalledWith(expect.objectContaining({ label: "meshes" }));
    expect(onToggleExpanded).not.toHaveBeenCalled();
    expect(onActivate).not.toHaveBeenCalled();
    expect(getAllByRole("treeitem")[0]).toHaveAttribute("aria-selected", "true");
  });

  // The open row and the keyboard cursor differ once the cursor moves on.
  it("marks the open row apart from where the keyboard stands", async () => {
    const { getAllByRole, getByText } = render({
      activeId: toFileItemId("readme.txt"),
      expanded: [toDirectoryItemId("meshes")],
    });

    await userEvent.click(getByText("ak74.ogf"));

    const rows: Array<HTMLElement> = getAllByRole("treeitem");
    const open: HTMLElement = rows[3];
    const cursor: HTMLElement = rows[1];

    expect(open).toHaveAttribute("aria-current", "true");
    expect(open).toHaveAttribute("aria-selected", "false");

    expect(cursor).toHaveAttribute("aria-selected", "true");
    expect(cursor).not.toHaveAttribute("aria-current");
  });

  it("marks nothing as open for a tree whose rows open nothing", () => {
    const { getAllByRole } = render();

    expect(getAllByRole("treeitem").every((it: HTMLElement) => !it.hasAttribute("aria-current"))).toBe(true);
  });

  it("selects a leaf on one click without opening it", async () => {
    const onActivate = jest.fn();
    const onSelect = jest.fn();
    const { getByText } = render({ onActivate, onSelect });

    await userEvent.click(getByText("readme.txt"));

    expect(onSelect).toHaveBeenCalledWith(expect.objectContaining({ label: "readme.txt" }));
    expect(onActivate).not.toHaveBeenCalled();
  });

  it("both opens and reports a directory on a double click", async () => {
    // The archive explorer selects a directory to extract it, so a directory click must be reported too.
    const onToggleExpanded = jest.fn();
    const onActivate = jest.fn();
    const { findByText, getByText } = render({ onToggleExpanded, onActivate });

    await userEvent.dblClick(getByText("meshes"));

    expect(onToggleExpanded).toHaveBeenCalledWith(toDirectoryItemId("meshes"));
    expect(onActivate).toHaveBeenCalledWith(expect.objectContaining({ label: "meshes" }));
    expect(await findByText("ak74.ogf")).toBeInTheDocument();
  });

  it("activates a leaf on a double click without toggling it", async () => {
    const onToggleExpanded = jest.fn();
    const onActivate = jest.fn();
    const { getByText } = render({ onToggleExpanded, onActivate });

    await userEvent.dblClick(getByText("readme.txt"));

    expect(onActivate).toHaveBeenCalledWith(expect.objectContaining({ label: "readme.txt" }));
    expect(onToggleExpanded).not.toHaveBeenCalled();
  });

  it("opens a directory from the chevron without moving the selection", async () => {
    const onToggleExpanded = jest.fn();
    const onSelect = jest.fn();
    const { getAllByRole, getAllByTestId, getByText } = render({ onToggleExpanded, onSelect });

    await userEvent.click(getByText("readme.txt"));
    onSelect.mockClear();

    await userEvent.click(getAllByTestId("virtualized-tree-chevron")[0]);

    expect(onToggleExpanded).toHaveBeenCalledWith(toDirectoryItemId("meshes"));
    expect(onSelect).not.toHaveBeenCalled();
    // The clicked leaf is still selected, now below the two rows the directory revealed.
    expect(getAllByRole("treeitem")[3]).toHaveAttribute("aria-selected", "true");
  });

  it("moves the selection with the arrow keys without moving focus off the tree", async () => {
    const onSelect = jest.fn();
    const onActivate = jest.fn();
    const { getAllByRole, getByRole } = render({ onSelect, onActivate });
    const treeElement: HTMLElement = getByRole("tree");

    treeElement.focus();
    await userEvent.keyboard("{ArrowDown}{ArrowDown}");

    // Focus stays on the tree, so a row can scroll out of the rendered window.
    expect(treeElement).toHaveFocus();
    expect(onSelect).toHaveBeenLastCalledWith(expect.objectContaining({ label: "readme.txt" }));
    expect(onActivate).not.toHaveBeenCalled();

    const rows: Array<HTMLElement> = getAllByRole("treeitem");

    expect(rows[1]).toHaveAttribute("aria-selected", "true");
    expect(treeElement).toHaveAttribute("aria-activedescendant", rows[1].id);
  });

  it("activates the selected row with enter, and does nothing with space", async () => {
    const onActivate = jest.fn();
    const onToggleExpanded = jest.fn();
    const { getByRole } = render({ onActivate, onToggleExpanded });

    getByRole("tree").focus();
    await userEvent.keyboard("{ArrowDown}");
    await userEvent.keyboard(" ");

    // Space is deliberately unbound, reserved for toggling a row in a multiple selection.
    expect(onActivate).not.toHaveBeenCalled();
    expect(onToggleExpanded).not.toHaveBeenCalled();

    await userEvent.keyboard("{Enter}");

    expect(onActivate).toHaveBeenCalledWith(expect.objectContaining({ label: "meshes" }));
    expect(onToggleExpanded).toHaveBeenCalledWith(toDirectoryItemId("meshes"));
  });

  it("opens a closed directory with the right arrow", async () => {
    const onToggleExpanded = jest.fn();
    const { getByRole } = render({ onToggleExpanded });

    getByRole("tree").focus();
    await userEvent.keyboard("{ArrowDown}{ArrowRight}");

    expect(onToggleExpanded).toHaveBeenCalledWith(toDirectoryItemId("meshes"));
  });

  it("steps to the next row with the right arrow once there is nothing left to open", async () => {
    const onToggleExpanded = jest.fn();
    const onSelect = jest.fn();
    const { getByRole } = render({ expanded: [toDirectoryItemId("meshes")], onToggleExpanded, onSelect });

    getByRole("tree").focus();
    // From the open directory into its first child, then past that leaf to its sibling.
    await userEvent.keyboard("{ArrowDown}{ArrowRight}{ArrowRight}");

    expect(onSelect).toHaveBeenLastCalledWith(expect.objectContaining({ label: "pm.ogf" }));
    expect(onToggleExpanded).not.toHaveBeenCalled();
  });

  it("holds the selection on the last row when the right arrow has nowhere to step", async () => {
    const onSelect = jest.fn();
    const { getByRole } = render({ onSelect });

    getByRole("tree").focus();
    await userEvent.keyboard("{ArrowDown}{ArrowDown}{ArrowRight}");

    expect(onSelect).toHaveBeenLastCalledWith(expect.objectContaining({ label: "readme.txt" }));
  });

  it("draws each row's actions at its end, their clicks neither selecting nor opening the row", async () => {
    const onPress = jest.fn();
    const onSelect = jest.fn();
    const onActivate = jest.fn();
    const onToggleExpanded = jest.fn();
    const { getByRole } = renderWithTheme(
      <VirtualizedTree<string>
        ariaLabel={"Visuals"}
        items={mockTree()}
        expandedIds={new Set()}
        selectedId={null}
        renderActions={(item: ITreeNode<string>) => (
          <button type={"button"} onClick={() => onPress(item.label)}>
            {`Hide ${item.label}`}
          </button>
        )}
        onSelect={onSelect}
        onActivate={onActivate}
        onToggleExpanded={onToggleExpanded}
      />
    );

    await userEvent.dblClick(getByRole("button", { name: "Hide meshes" }));

    expect(onPress).toHaveBeenCalledWith("meshes");
    expect(onSelect).not.toHaveBeenCalled();
    expect(onActivate).not.toHaveBeenCalled();
    expect(onToggleExpanded).not.toHaveBeenCalled();
  });

  // Keys bubble from a row's control to the tree, which must ignore them.
  it("leaves the keys of a row's action to the action, the tree neither opening nor moving for them", async () => {
    const onPress = jest.fn();
    const onSelect = jest.fn();
    const onActivate = jest.fn();
    const onToggleExpanded = jest.fn();
    const { getByRole } = renderWithTheme(
      <VirtualizedTree<string>
        ariaLabel={"Visuals"}
        items={mockTree()}
        expandedIds={new Set()}
        selectedId={null}
        renderActions={(item: ITreeNode<string>) => (
          <button type={"button"} onClick={() => onPress(item.label)}>
            {`Hide ${item.label}`}
          </button>
        )}
        onSelect={onSelect}
        onActivate={onActivate}
        onToggleExpanded={onToggleExpanded}
      />
    );

    getByRole("button", { name: "Hide meshes" }).focus();
    await userEvent.keyboard("{Enter}{ArrowDown}{ArrowRight}");

    expect(onPress).toHaveBeenCalledWith("meshes");
    expect(onSelect).not.toHaveBeenCalled();
    expect(onActivate).not.toHaveBeenCalled();
    expect(onToggleExpanded).not.toHaveBeenCalled();
  });

  // The new row lies past the content until the virtualizer grows it, and a browser clamps the scroll to the content.
  it("scrolls to a row chosen as its directory opens, once the content reaches it", async () => {
    function Revealing(): ReactElement {
      const state: IUseTreeState = useTreeState();

      return (
        <>
          <button type={"button"} onClick={() => state.reveal(toFileItemId(getAt("meshes", "pm.ogf")))}>
            Reveal
          </button>
          <VirtualizedTree<string>
            ariaLabel={"Visuals"}
            rowHeight={44}
            items={mockTree()}
            expandedIds={state.expandedIds}
            selectedId={state.selectedId}
            onSelect={() => {}}
            onActivate={() => {}}
            onToggleExpanded={state.toggleExpanded}
          />
        </>
      );
    }

    const view: RenderResult = renderWithTheme(<Revealing />);
    const tree: HTMLElement = view.getByRole("tree");
    const content: HTMLElement = tree.firstElementChild as HTMLElement;
    let scrollTop: number = 0;

    // A scroller one row tall over the content as the virtualizer sizes it.
    Object.defineProperties(tree, {
      clientHeight: { get: () => 44 },
      scrollHeight: { get: () => parseFloat(content.style.height) || 0 },
      scrollTop: {
        get: () => scrollTop,
        set: (value: number) => {
          scrollTop = Math.max(0, Math.min(value, tree.scrollHeight - tree.clientHeight));
        },
      },
    });

    await userEvent.click(view.getByRole("button", { name: "Reveal" }));

    // The third of four rows, with one row visible.
    expect(scrollTop).toBe(2 * 44);
  });

  // Windowing is not tested here: jsdom has no layout and the virtualizer measures through a throttled ResizeObserver,
  // so every row renders.
});
