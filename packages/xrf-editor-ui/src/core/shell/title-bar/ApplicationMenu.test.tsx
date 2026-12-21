import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act, RenderResult, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ReactElement, ReactNode, useState } from "react";
import { useLocation } from "react-router-dom";

import { IToolDocument, useEditSeal } from "@/core/editing";
import {
  IMockEditedDocument,
  mockEditedDocument,
  mockToolDocument,
} from "@/core/editing/fixtures/edited-document.mocks";
import { KeybindsDispatcher } from "@/core/keybinds";
import { NotificationsService } from "@/core/notifications/services";
import { SettingsDialog } from "@/core/settings-dialog/components/SettingsDialog";
import { CLOSE_TOOL_KEYBIND_COMMAND } from "@/core/shell/commands";
import { useShellMenus } from "@/core/shell/contributions";
import { useShellToolRoute } from "@/core/shell/frame/use-shell-tool-route";
import { useToolBusy, useToolDocument } from "@/core/shell/lifecycle";
import { EMenuEntryKind, IMenuContribution } from "@/core/shell/menu/lib";
import { useShellOwnMenus } from "@/core/shell/menu/use-shell-own-menus";
import { ApplicationMenu } from "@/core/shell/title-bar/ApplicationMenu";
import { clearLocalStorage } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";
import { SPRITE_EQUIPMENT_EDITOR_MENU } from "@/tools/sprite-equipment-editor/menus";

const PLANNED_ROUTE: string = "/level-compiler";

function Location({ unsavedCount = 0, isBusy = false }: { unsavedCount?: number; isBusy?: boolean }): ReactElement {
  const { pathname } = useLocation();
  const [document] = useState<IToolDocument>(() => mockToolDocument(unsavedCount));

  useToolDocument(document);
  useToolBusy(isBusy);

  return <div>at {pathname}</div>;
}

function SpriteMenuPublisher({ onRepack }: { onRepack: () => void }): ReactElement {
  useShellMenus(
    (): Array<IMenuContribution> => [
      {
        section: SPRITE_EQUIPMENT_EDITOR_MENU.sections.sprite,
        entries: [
          { kind: EMenuEntryKind.ACTION, id: "sprite-equipment-editor/repack", label: "Repack", onSelect: onRepack },
        ],
      },
    ],
    [onRepack]
  );

  return <div>sprite editor</div>;
}

function SpriteSubmenuPublisher({ onChoose }: { onChoose: () => void }): ReactElement {
  useShellMenus(
    (): Array<IMenuContribution> => [
      {
        section: SPRITE_EQUIPMENT_EDITOR_MENU.sections.sprite,
        entries: [
          {
            kind: EMenuEntryKind.SUBMENU,
            id: "sprite-equipment-editor/grid",
            label: "Grid",
            sections: [
              [],
              [
                { kind: EMenuEntryKind.CHOICE, id: "test/fine", label: "Fine", isChosen: true, onChoose },
                { kind: EMenuEntryKind.CHOICE, id: "test/coarse", label: "Coarse", isChosen: false, onChoose },
              ],
              [
                {
                  kind: EMenuEntryKind.TOGGLE,
                  id: "test/lock",
                  label: "Lock",
                  command: CLOSE_TOOL_KEYBIND_COMMAND,
                  isChecked: false,
                  onToggle: jest.fn(),
                },
              ],
            ],
          },
        ],
      },
    ],
    [onChoose]
  );

  return <div>sprite editor</div>;
}

function EditedTool({ document }: { document: IToolDocument }): ReactElement {
  useToolDocument(document);
  useEditSeal();

  return <input aria-label={"field"} />;
}

/** Publishes the shell's own entries and lets Close leave the tool, as the frame does around the menu. */
function ShellOwnMenus(): null {
  useShellOwnMenus();
  useShellToolRoute();

  return null;
}

/** The menu beside the content, with whatever part of the shell a case reaches through it, such as settings. */
function renderMenu(content: ReactElement, route: string, shell: ReactNode = null): RenderResult {
  return renderWithProviders(
    <>
      <ShellOwnMenus />
      <ApplicationMenu />
      {content}
      {shell}
    </>,
    { bindings: [NotificationsService], route }
  );
}

async function openMenu(result: RenderResult, name: string): Promise<void> {
  // The click opens File itself; any other menu is one more click along the bar.
  await userEvent.click(result.getByRole("button", { name: "Menu" }));

  if (name !== "File") {
    // Pointing at another menu while one is open switches to it; a click there would close it again.
    await userEvent.hover(result.getByRole("menuitem", { name }));
  }
}

describe("ApplicationMenu", () => {
  beforeEach(() => clearLocalStorage());

  it("opens File at once when the menu button is clicked", async () => {
    const result: RenderResult = renderMenu(<Location />, PLANNED_ROUTE);

    await userEvent.click(result.getByRole("button", { name: "Menu" }));

    expect(result.getByRole("menu", { name: "File" })).toBeInTheDocument();
  });

  it("closes the open tool from File and goes back to all tools", async () => {
    const result: RenderResult = renderMenu(<Location />, PLANNED_ROUTE);

    await openMenu(result, "File");
    await userEvent.click(result.getByRole("menuitem", { name: /^Close/ }));

    expect(await result.findByText("at /")).toBeInTheDocument();
    expect(result.queryByRole("menubar")).not.toBeInTheDocument();
  });

  it("asks before closing a tool that holds unsaved work", async () => {
    const result: RenderResult = renderMenu(<Location unsavedCount={2} />, PLANNED_ROUTE);

    await openMenu(result, "File");
    await userEvent.click(result.getByRole("menuitem", { name: /^Close/ }));

    expect(result.getByText("Leave without saving?")).toBeInTheDocument();
    expect(result.getByText(`at ${PLANNED_ROUTE}`)).toBeInTheDocument();
  });

  it("offers Close only while a tool is open", async () => {
    const result: RenderResult = renderMenu(<Location />, "/");

    await openMenu(result, "File");

    expect(result.getByRole("menuitem", { name: /^Close/ })).toHaveAttribute("aria-disabled", "true");
    expect(result.getByRole("menuitem", { name: /^Settings/ })).not.toHaveAttribute("aria-disabled");
  });

  it("offers no Close while the open tool is busy, since leaving would strand what it runs", async () => {
    const result: RenderResult = renderMenu(<Location isBusy />, PLANNED_ROUTE);

    await openMenu(result, "File");

    expect(result.getByRole("menuitem", { name: /^Close/ })).toHaveAttribute("aria-disabled", "true");
  });

  it("draws a tool's own menus between File and Help, holding what the tool publishes", async () => {
    const onRepack = jest.fn();
    // The tool's services load before its content, as they do in the window.
    const result: RenderResult = await act(async () =>
      renderMenu(<SpriteMenuPublisher onRepack={onRepack} />, "/sprite-equipment-editor")
    );

    await result.findByText("sprite editor");
    await userEvent.click(result.getByRole("button", { name: "Menu" }));

    const bar: HTMLElement = result.getByRole("menubar");

    expect(
      within(bar)
        .getAllByRole("menuitem")
        .map((it: HTMLElement) => it.textContent)
    ).toEqual(["File", "Edit", "Sprite", "Help"]);

    await userEvent.hover(within(bar).getByRole("menuitem", { name: "Sprite" }));
    await userEvent.click(result.getByRole("menuitem", { name: "Repack" }));

    expect(onRepack).toHaveBeenCalledTimes(1);
  });

  it("draws a published submenu with its choices, its empty runs dropped and a toggle's chord", async () => {
    const onChoose = jest.fn();
    const result: RenderResult = await act(async () =>
      renderMenu(<SpriteSubmenuPublisher onChoose={onChoose} />, "/sprite-equipment-editor")
    );

    await result.findByText("sprite editor");
    await openMenu(result, "Sprite");
    await userEvent.click(result.getByRole("menuitem", { name: "Grid" }));

    const grid: HTMLElement = result.getByRole("menu", { name: "Grid" });

    expect(within(grid).getAllByRole("separator")).toHaveLength(1);
    expect(within(grid).getByRole("menuitemradio", { name: "Fine" })).toHaveAttribute("aria-checked", "true");
    expect(within(grid).getByRole("menuitemcheckbox", { name: /^Lock/ }).textContent).toMatch(/W$/);

    await userEvent.click(within(grid).getByRole("menuitemradio", { name: "Coarse" }));

    expect(onChoose).toHaveBeenCalledTimes(1);
    expect(result.getByRole("menu", { name: "Grid" })).toBeInTheDocument();
  });

  it("opens from Alt pressed on its own, and not from Alt held through a click", async () => {
    const result: RenderResult = renderMenu(<Location />, PLANNED_ROUTE);

    await userEvent.keyboard("{Alt>}");
    await userEvent.click(result.getByText(`at ${PLANNED_ROUTE}`));
    await userEvent.keyboard("{/Alt}");

    expect(result.queryByRole("menubar")).not.toBeInTheDocument();

    await userEvent.keyboard("{Alt}");

    expect(result.getByRole("menubar")).toBeInTheDocument();
    expect(result.getByRole("menuitem", { name: "File" })).toHaveFocus();
  });

  it("lets no shortcut reach the tool while the menubar holds the keyboard", async () => {
    const result: RenderResult = renderMenu(<Location />, PLANNED_ROUTE, <KeybindsDispatcher />);

    await userEvent.keyboard("{F10}");
    await userEvent.keyboard("{Control>}w{/Control}");

    expect(result.getByText(`at ${PLANNED_ROUTE}`)).toBeInTheDocument();

    await userEvent.keyboard("{Escape}");
    await userEvent.keyboard("{Control>}w{/Control}");

    expect(await result.findByText("at /")).toBeInTheDocument();
  });

  it("opens settings at About from Help", async () => {
    const result: RenderResult = renderMenu(<Location />, PLANNED_ROUTE, <SettingsDialog />);

    await openMenu(result, "Help");
    await userEvent.click(result.getByRole("menuitem", { name: "About" }));

    const dialog: HTMLElement = result.getByRole("dialog", { name: "Settings" });

    expect(within(dialog).getByRole("button", { name: "About" })).toHaveClass("Mui-selected");
  });

  it("offers Edit on every screen, with nothing to choose where no document is open", async () => {
    const result: RenderResult = renderMenu(<Location />, "/");

    await openMenu(result, "Edit");

    expect(result.getByRole("menuitem", { name: /^Undo/ })).toHaveAttribute("aria-disabled", "true");
    expect(result.getByRole("menuitem", { name: /^Redo/ })).toHaveAttribute("aria-disabled", "true");
  });

  it("undoes the open document's named step from Edit, whatever had the focus", async () => {
    const { document, part, tool }: IMockEditedDocument = mockEditedDocument();
    const result: RenderResult = renderMenu(<EditedTool document={tool} />, PLANNED_ROUTE);

    act(() => document.edit("Move wpn_ak74", () => part.change({ x: 1 })));
    await userEvent.type(result.getByLabelText("field"), "typed");
    await openMenu(result, "Edit");

    expect(part.get("x")).toBe(1);

    await userEvent.click(result.getByRole("menuitem", { name: /^Undo Move wpn_ak74/ }));

    expect(part.get("x")).toBe(0);
    expect(result.getByLabelText("field")).toHaveValue("typed");

    // The bar shown from the keyboard, with the caret on the rows.
    act(() => result.getByLabelText("field").focus());
    await userEvent.keyboard("{F10}{ArrowRight}{ArrowDown}");
    await userEvent.keyboard("{ArrowDown}{Enter}");

    expect(part.get("x")).toBe(1);
  });

  it("leaves a gesture going while the menubar is opened and put away", async () => {
    const { document, part, tool }: IMockEditedDocument = mockEditedDocument();
    const result: RenderResult = renderMenu(<EditedTool document={tool} />, PLANNED_ROUTE);
    const gesture = document.begin("Drag");

    act(() => gesture.change(() => part.change({ x: 1 })));
    await openMenu(result, "Edit");
    await userEvent.keyboard("{Escape}");
    act(() => gesture.change(() => part.change({ x: 2 })));
    act(() => gesture.cancel());

    expect(part.get("x")).toBe(0);
    expect(document.history.undoLabel).toBeNull();
  });
});
