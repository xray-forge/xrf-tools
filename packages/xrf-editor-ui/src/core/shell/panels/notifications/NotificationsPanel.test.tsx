import { describe, expect, it } from "@jest/globals";
import { act, RenderResult } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";

import { ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { NotificationsService } from "@/core/notifications/services";
import { EToolId } from "@/core/routing/tool";
import { SettingsService } from "@/core/settings/services/settings.service";
import { NotificationsPanel } from "@/core/shell/panels/notifications/NotificationsPanel";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

interface IPanelRender {
  render: RenderResult;
  service: NotificationsService;
}

function renderPanel(seed: Array<INotificationPayload> = [], isDevModeEnabled: boolean = false): IPanelRender {
  const container: Container = mockContainer();
  const service: NotificationsService = container.get(NotificationsService);
  const settingsService: SettingsService = container.get(SettingsService);

  settingsService.setDevModeEnabled(isDevModeEnabled);
  seed.forEach((payload: INotificationPayload) => service.push(payload));

  return {
    render: renderWithProviders(<NotificationsPanel />, { container }),
    service,
  };
}

describe("NotificationsPanel", () => {
  it("says nothing has happened rather than showing an empty box", () => {
    const { render } = renderPanel();

    expect(render.getByText(/Nothing has been reported yet/)).toBeInTheDocument();
    expect(render.getByRole("button", { name: "Clear all" })).toBeDisabled();
  });

  it("names the tool a record came from the way the rail does", () => {
    const { render } = renderPanel([
      {
        severity: ENotificationSeverity.SUCCESS,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Extracted textures",
      },
    ]);

    expect(render.getByText("Extracted textures")).toBeInTheDocument();
    expect(render.getByText("Archives explorer")).toBeInTheDocument();
  });

  it("shows the newest record first", () => {
    const { render } = renderPanel([
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Older" },
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Newer" },
    ]);

    const titles: Array<string> = render.getAllByText(/Older|Newer/).map((it: HTMLElement) => it.textContent as string);

    expect(titles).toEqual(["Newer", "Older"]);
  });

  it("reads what it was opened onto", () => {
    const { service } = renderPanel([
      { severity: ENotificationSeverity.ERROR, source: EToolId.ARCHIVES_EXPLORER, title: "Failed" },
    ]);

    expect(service.unreadCount).toBe(0);
  });

  it("reads what arrives while it is open", () => {
    const { service } = renderPanel();

    act(() =>
      service.push({ severity: ENotificationSeverity.ERROR, source: EToolId.ARCHIVES_EXPLORER, title: "Failed" })
    );

    // Otherwise the badge would count records the user is looking at, with no way to clear it.
    expect(service.unreadCount).toBe(0);
  });

  it("keeps details out of the way until they are asked for", async () => {
    const { render } = renderPanel([
      {
        details: "Read 4128 entries\nC:\\gamedata\\gamedata.db0",
        severity: ENotificationSeverity.INFO,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Opened archive",
      },
    ]);

    expect(render.queryByText(/gamedata\.db0/)).not.toBeInTheDocument();

    await userEvent.click(render.getByLabelText("Show details"));

    expect(render.getByText(/gamedata\.db0/)).toBeInTheDocument();
  });

  it("states why a failure failed without being asked", async () => {
    const { render } = renderPanel([
      {
        details: "Access denied\nC:\\out\\system.ltx",
        severity: ENotificationSeverity.ERROR,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Could not extract",
      },
    ]);

    // The first line of a failure is its reason, and the ellipsis shows there is more.
    expect(render.getByText("Access denied …")).toBeInTheDocument();
    expect(render.queryByText(/system\.ltx/)).not.toBeInTheDocument();

    await userEvent.click(render.getByLabelText("Show details"));

    expect(render.getByText(/system\.ltx/)).toBeInTheDocument();
  });

  it("cuts a long body off with an ellipsis until the rest is asked for", async () => {
    const lines: Array<string> = Array.from({ length: 12 }, (_, index: number) => `line ${index + 1}`);
    const { render } = renderPanel([
      {
        details: lines.join("\n"),
        severity: ENotificationSeverity.INFO,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Read archive",
      },
    ]);

    await userEvent.click(render.getByLabelText("Show details"));

    // A long body is cut, so it does not push the other records away, and an ellipsis marks the cut.
    expect(render.getByText(/…/)).toBeInTheDocument();
    expect(render.queryByText(/line 9/)).not.toBeInTheDocument();

    await userEvent.click(render.getByRole("button", { name: "Show all 12 lines" }));

    expect(render.getByText(/line 12/)).toBeInTheDocument();
  });

  it("spends no line previewing a routine outcome", () => {
    const { render } = renderPanel([
      {
        details: "Wrote 214 files",
        severity: ENotificationSeverity.SUCCESS,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Extracted textures",
      },
    ]);

    expect(render.queryByText("Wrote 214 files")).not.toBeInTheDocument();
  });

  it("keeps one record open at a time", async () => {
    const { render } = renderPanel([
      {
        details: "Older body",
        severity: ENotificationSeverity.INFO,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Older",
      },
      {
        details: "Newer body",
        severity: ENotificationSeverity.INFO,
        source: EToolId.ARCHIVES_EXPLORER,
        title: "Newer",
      },
    ]);

    await userEvent.click(render.getAllByLabelText("Show details")[0]);

    expect(render.getByText("Newer body")).toBeInTheDocument();

    await userEvent.click(render.getAllByLabelText("Show details")[0]);

    // Two open bodies would leave no room for the other records.
    expect(render.queryByText("Newer body")).not.toBeInTheDocument();
    expect(render.getByText("Older body")).toBeInTheDocument();
  });

  it("collapses a repeated outcome into one counted row", () => {
    const { render } = renderPanel([
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Rebuilt index" },
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Rebuilt index" },
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Rebuilt index" },
    ]);

    expect(render.getAllByText("Rebuilt index")).toHaveLength(1);
    expect(render.getByText("×3")).toBeInTheDocument();
  });

  it("names the tool on every record, however long the run from it", () => {
    const { render } = renderPanel([
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Older" },
      { severity: ENotificationSeverity.SUCCESS, source: EToolId.ARCHIVES_EXPLORER, title: "Newer" },
    ]);

    // Every row names the tool that reported it.
    expect(render.getAllByText("Archives explorer")).toHaveLength(2);
  });

  it("offers no expander for a record with nothing more to say", () => {
    const { render } = renderPanel([
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Nothing to expand" },
    ]);

    expect(render.queryByLabelText("Show details")).not.toBeInTheDocument();
  });

  it("hides dev traces while dev mode is off", () => {
    const { render } = renderPanel([
      { severity: ENotificationSeverity.DEV, source: EToolId.SPRITE_EQUIPMENT_EDITOR, title: "grid recomputed" },
      {
        severity: ENotificationSeverity.SUCCESS,
        source: EToolId.SPRITE_EQUIPMENT_EDITOR,
        title: "Packed sprite",
      },
    ]);

    expect(render.getByText("Packed sprite")).toBeInTheDocument();
    expect(render.queryByText("grid recomputed")).not.toBeInTheDocument();
  });

  it("reveals traces that were recorded before dev mode was turned on", () => {
    const { render } = renderPanel(
      [
        {
          severity: ENotificationSeverity.DEV,
          source: EToolId.SPRITE_EQUIPMENT_EDITOR,
          title: "grid recomputed",
        },
      ],
      true
    );

    // Developer records are kept while hidden, so the switch also shows what happened before it.
    expect(render.getByText("grid recomputed")).toBeInTheDocument();
    // The terminal icon and the monospace face mark a trace, without a badge that would take another line.
    expect(render.getByTestId("TerminalIcon")).toBeInTheDocument();
  });

  it("does not mark a real outcome as a dev trace", () => {
    const { render } = renderPanel(
      [
        {
          severity: ENotificationSeverity.SUCCESS,
          source: EToolId.SPRITE_EQUIPMENT_EDITOR,
          title: "Packed sprite",
        },
      ],
      true
    );

    expect(render.queryByTestId("TerminalIcon")).not.toBeInTheDocument();
  });

  it("clears the log on request", async () => {
    const { render, service } = renderPanel([
      { severity: ENotificationSeverity.INFO, source: EToolId.ARCHIVES_EXPLORER, title: "Something" },
    ]);

    await userEvent.click(render.getByRole("button", { name: "Clear all" }));

    expect(service.notifications).toHaveLength(0);
    expect(render.getByText(/Nothing has been reported yet/)).toBeInTheDocument();
  });
});
