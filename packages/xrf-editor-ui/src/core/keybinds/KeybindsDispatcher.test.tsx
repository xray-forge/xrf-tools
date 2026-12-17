import { describe, expect, it, jest } from "@jest/globals";
import { act, fireEvent } from "@testing-library/react";
import { Container, Injectable } from "@wirestate/core";
import { Logger } from "@xrf/logging";

import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand, KeybindCommand } from "@/core/commands";
import { ActiveDocumentService } from "@/core/editing";
import { IMockEditedDocument, mockEditedDocument } from "@/core/editing/fixtures/edited-document.mocks";
import { HelpService } from "@/core/help/services/help.service";
import { KEYMAP_ROOT_COMMANDS } from "@/core/keybinds/lib/keymap-root-commands";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { IToolDescriptor } from "@/core/routing/tool";
import { FOCUS_SEARCH_KEYBIND_COMMAND } from "@/core/search/commands";
import { SettingsService } from "@/core/settings/services/settings.service";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { ARCHIVES_EXPLORER_TOOL } from "@/tools/archives-explorer";
import { SPRITE_EQUIPMENT_EDITOR_TOOL } from "@/tools/sprite-equipment-editor";
import { RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND } from "@/tools/sprite-equipment-editor/commands";

import { KeybindsDispatcher } from "./KeybindsDispatcher";

const UNHELPED_TOOL: IToolDescriptor = { ...ARCHIVES_EXPLORER_TOOL, help: undefined };

@Injectable()
class SearchFixtureService {
  public calls: number = 0;

  @KeybindCommand(FOCUS_SEARCH_KEYBIND_COMMAND)
  public focus(): void {
    this.calls += 1;
  }
}

@Injectable()
class ReloadFixtureService {
  public calls: number = 0;

  @KeybindCommand(RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND)
  public reload(): void {
    this.calls += 1;
  }
}

interface IDispatcherHarness {
  container: Container;
  field: HTMLElement;
  guarded: HTMLElement;
  search: SearchFixtureService;
}

function route(container: Container, tool: IToolDescriptor): void {
  act(() => container.get(ShellToolService).follow(tool, false, () => undefined));
}

function renderDispatcher(tool: IToolDescriptor = ARCHIVES_EXPLORER_TOOL): IDispatcherHarness {
  const container: Container = mockContainer([SearchFixtureService]);

  const { getByLabelText } = renderWithProviders(
    <>
      <input aria-label={"field"} />
      <div aria-label={"guarded"} onKeyDown={(event) => event.stopPropagation()} />
      <KeybindsDispatcher />
    </>,
    { container, route: tool.path }
  );

  route(container, tool);

  return {
    container,
    field: getByLabelText("field"),
    guarded: getByLabelText("guarded"),
    search: container.get(SearchFixtureService),
  };
}

describe("KeybindsDispatcher", () => {
  it("runs the command a chord names", () => {
    const { container } = renderDispatcher();
    const helpService: HelpService = container.get(HelpService);

    const event: KeyboardEvent = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "F1" });

    fireEvent(window, event);

    expect(helpService.isOpen).toBe(true);
    expect(event.defaultPrevented).toBe(true);
  });

  it("leaves the key alone when the command's own guard refuses it", () => {
    // The tool authored no help, so nothing should consume F1 on its behalf.
    const { container } = renderDispatcher(UNHELPED_TOOL);
    const helpService: HelpService = container.get(HelpService);

    const event: KeyboardEvent = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "F1" });

    fireEvent(window, event);

    expect(helpService.isOpen).toBe(false);
    expect(event.defaultPrevented).toBe(false);
  });

  it("withholds a bare chord from a text field while a modified one still reaches it", () => {
    const { field, search } = renderDispatcher();

    fireEvent.keyDown(field, { key: "/" });

    expect(search.calls).toBe(0);

    fireEvent.keyDown(field, { ctrlKey: true, key: "k" });

    expect(search.calls).toBe(1);
  });

  it("runs a bare chord outside a text field", () => {
    const { search } = renderDispatcher();

    fireEvent.keyDown(document.body, { key: "/" });

    expect(search.calls).toBe(1);
  });

  it("yields to a control that handles the key itself", () => {
    const { guarded, search } = renderDispatcher();

    fireEvent.keyDown(guarded, { ctrlKey: true, key: "k" });

    expect(search.calls).toBe(0);
  });

  it("ignores a repeat, so a held key is not an action run sixty times", () => {
    const { search } = renderDispatcher();

    fireEvent.keyDown(document.body, { ctrlKey: true, key: "k", repeat: true });

    expect(search.calls).toBe(0);
  });

  it("stays out of the way while a modal has the screen", () => {
    const { search } = renderDispatcher();

    const dialog: HTMLElement = document.createElement("div");

    dialog.setAttribute("aria-modal", "true");
    document.body.appendChild(dialog);

    const event: KeyboardEvent = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "/" });

    fireEvent(document.body, event);

    expect(search.calls).toBe(0);
    expect(event.defaultPrevented).toBe(false);

    dialog.remove();
  });

  it("warns in dev mode about a chord nothing implements, and not about one a guard refused", () => {
    const warn = jest.spyOn(Logger, "warn").mockImplementation(() => undefined);

    try {
      // No fixture service, so the archives explorer's search chord resolves to a command with no handler at all.
      const container: Container = mockContainer();

      renderWithProviders(<KeybindsDispatcher />, { container, route: UNHELPED_TOOL.path });

      route(container, UNHELPED_TOOL);
      act(() => container.get(SettingsService).setDevModeEnabled(true));

      fireEvent.keyDown(document.body, { key: "/" });

      expect(warn).toHaveBeenCalledTimes(1);

      // Help is implemented and its guard refuses, which is enablement working rather than anything to report.
      fireEvent.keyDown(document.body, { key: "F1" });

      expect(warn).toHaveBeenCalledTimes(1);
    } finally {
      warn.mockRestore();
    }
  });

  it.each([
    [SPRITE_EQUIPMENT_EDITOR_TOOL, 1],
    [ARCHIVES_EXPLORER_TOOL, 0],
  ])("reaches a tool's own command in $path and nowhere else", (tool: IToolDescriptor, expected: number) => {
    // Left unprovisioned: the container provider provisions it, which is also what binds the fixture's handler.
    const container: Container = mockContainer([ReloadFixtureService]);

    renderWithProviders(<KeybindsDispatcher />, { container, route: tool.path });
    route(container, tool);
    fireEvent.keyDown(document.body, { key: "F5" });

    // The handler is bound either way; only the routed tool's declarations put F5 in the keymap.
    expect(container.get(ReloadFixtureService).calls).toBe(expected);
  });

  describe("undo and redo", () => {
    function renderEditedDocument(): IDispatcherHarness & IMockEditedDocument {
      const harness: IDispatcherHarness = renderDispatcher();
      const mocked: IMockEditedDocument = mockEditedDocument();

      act(() => {
        harness.container.get(ActiveDocumentService).publish(mocked.document);

        for (const x of [1, 2, 3]) {
          mocked.document.history.seal();
          mocked.document.edit("Set", () => mocked.part.change({ x }));
        }
      });

      return { ...harness, ...mocked };
    }

    function press(target: Element, init: KeyboardEventInit): KeyboardEvent {
      const event: KeyboardEvent = new KeyboardEvent("keydown", {
        bubbles: true,
        cancelable: true,
        ctrlKey: true,
        ...init,
      });

      fireEvent(target, event);

      return event;
    }

    it("reaches the open document, and goes on while the key is held", () => {
      const { part } = renderEditedDocument();

      press(document.body, { key: "z" });
      press(document.body, { key: "z", repeat: true });

      expect(part.get("x")).toBe(1);

      press(document.body, { key: "Z", shiftKey: true });
      press(document.body, { key: "y", repeat: true });

      expect(part.get("x")).toBe(3);
    });

    it("leaves a text field its own undo, and takes the key from a slider", () => {
      const { field, part } = renderEditedDocument();

      expect(press(field, { key: "z" }).defaultPrevented).toBe(false);
      expect(part.get("x")).toBe(3);

      const slider: HTMLInputElement = document.createElement("input");

      slider.type = "range";
      document.body.appendChild(slider);

      expect(press(slider, { key: "z" }).defaultPrevented).toBe(true);
      expect(part.get("x")).toBe(2);

      slider.remove();
    });

    it("keeps the key from the webview with nothing to undo, which would undo in a field left before", () => {
      renderDispatcher();

      expect(press(document.body, { key: "z" }).defaultPrevented).toBe(true);
    });

    it("keeps the repeats of a held key from the webview for a command that does not run again", () => {
      const command: IKeybindCommand = defineKeybindCommand({
        category: EKeybindCommandCategory.EDITING,
        chords: ["mod+z"],
        description: "Fixture.",
        id: "fixture/once",
        isNativeInText: true,
        label: "Once",
      });

      renderWithProviders(<KeybindsDispatcher />, {
        container: mockContainer([{ token: KEYMAP_ROOT_COMMANDS, value: [command] }]),
      });

      expect(press(document.body, { key: "z", repeat: true }).defaultPrevented).toBe(true);
    });

    it("undoes nothing behind a dialog, and keeps the key all the same", () => {
      const { part } = renderEditedDocument();
      const dialog: HTMLElement = document.createElement("div");

      dialog.setAttribute("aria-modal", "true");
      document.body.appendChild(dialog);

      expect(press(document.body, { key: "z" }).defaultPrevented).toBe(true);
      expect(part.get("x")).toBe(3);

      dialog.remove();
    });
  });
});
