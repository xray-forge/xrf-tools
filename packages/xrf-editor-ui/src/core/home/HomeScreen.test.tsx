import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";

import { KeybindCommandsService } from "@/core/commands";
import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor, IToolGroup } from "@/core/routing/tool";
import { FOCUS_SEARCH_KEYBIND_COMMAND } from "@/core/search/commands";
import { TCatalogView } from "@/core/settings/lib/catalog-view";
import { SettingsService } from "@/core/settings/services/settings.service";
import { clearLocalStorage, DEV_MODE_STORAGE_KEY, getLocalStorageValue, setLocalStorageValue } from "@/core/storage";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

import { HomeScreen } from "./HomeScreen";

const TOOLS: ReadonlyArray<IToolDescriptor> = [
  {
    Component: () => null,
    description: "Browse packed spawn files",
    group: EToolGroupId.SPAWNS,
    icon: <span />,
    id: EToolId.XRAY_SPAWN_EDITOR,
    label: "Spawn editor",
    path: "/xray-spawn-editor",
    status: EToolStatus.READY,
    platform: EToolPlatform.XRAY,
  },
  {
    Component: () => null,
    description: "Browse database archives",
    group: EToolGroupId.ARCHIVES,
    icon: <span />,
    id: EToolId.ARCHIVES_EXPLORER,
    label: "Archives editor",
    path: "/archives-explorer",
    platform: EToolPlatform.XRF,
    status: EToolStatus.READY,
  },
  {
    Component: () => null,
    description: "Pack a directory into game archives",
    group: EToolGroupId.ARCHIVES,
    icon: <span />,
    id: EToolId.ARCHIVES_PACKER,
    label: "Archives packer",
    path: "/archives-packer",
    platform: EToolPlatform.XRF,
    status: EToolStatus.PLANNED,
  },
];

const GROUPS: ReadonlyArray<IToolGroup> = [
  {
    accent: { light: "#000000", dark: "#ffffff" },
    id: EToolGroupId.ARCHIVES,
    icon: <span />,
    label: "Archives",
  },
  {
    accent: { light: "#000000", dark: "#ffffff" },
    id: EToolGroupId.SPAWNS,
    icon: <span />,
    label: "Spawns",
  },
];

function renderHome() {
  return renderWithProviders(<HomeScreen tools={TOOLS} groups={GROUPS} />);
}

function getToolNames(catalog: HTMLElement): Array<string> {
  return within(catalog)
    .getAllByRole("button")
    .map((button: HTMLElement) => button.getAttribute("aria-label"))
    .filter((label: string | null): label is string => label !== null);
}

describe("HomeScreen", () => {
  beforeEach(() => {
    clearLocalStorage();
    setLocalStorageValue(DEV_MODE_STORAGE_KEY, "true");
  });

  it.each<TCatalogView>(["rows", "grid"])(
    "hides planned tools and empty groups in %s outside dev mode",
    async (view) => {
      const container: Container = mockContainer();
      const settings: SettingsService = container.get(SettingsService);
      const tools: Array<IToolDescriptor> = TOOLS.map((tool) =>
        tool.group === EToolGroupId.SPAWNS ? { ...tool, status: EToolStatus.PLANNED } : tool
      );

      settings.setDevModeEnabled(false);
      settings.setCatalogView(view);

      const { getByLabelText, getByRole, getByTestId, getByText, queryByRole, queryByText } = renderWithProviders(
        <HomeScreen tools={tools} groups={GROUPS} />,
        { container }
      );

      expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Archives editor"]);
      expect(getByText("1 tool · 1 group")).toBeInTheDocument();
      expect(getByRole("button", { name: "All 1" })).toHaveAttribute("aria-pressed", "true");
      expect(getByRole("button", { name: "Archives 1" })).toBeInTheDocument();
      expect(queryByRole("button", { name: "Spawns 1" })).not.toBeInTheDocument();
      expect(queryByText("Spawns")).not.toBeInTheDocument();

      await userEvent.click(getByLabelText("Search tools"));
      await userEvent.paste("archives");

      expect(getByText("1 match")).toBeInTheDocument();
      expect(queryByRole("button", { name: "Archives packer" })).not.toBeInTheDocument();

      fireEvent.change(getByLabelText("Search tools"), { target: { value: "spawn" } });

      expect(getByText("No tools match")).toBeInTheDocument();
    }
  );

  it.each<TCatalogView>(["rows", "grid"])("ends %s with the X-Ray tools under their own heading", (view) => {
    setLocalStorageValue("xrf.preference.catalog-view", view);

    const tools: Array<IToolDescriptor> = TOOLS.map((tool) =>
      tool.id === EToolId.ARCHIVES_PACKER ? { ...tool, platform: EToolPlatform.XRAY } : tool
    );
    const { getAllByRole, getByRole, getByTestId, getByText } = renderWithProviders(
      <HomeScreen tools={tools} groups={GROUPS} />
    );

    expect(getAllByRole("heading", { level: 2 }).map((heading: HTMLElement) => heading.textContent)).toEqual([
      "Archives",
      "X-Ray",
      "Archives",
      "Spawns",
    ]);
    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Archives editor", "Archives packer", "Spawn editor"]);
    // A group on both platforms is still one group.
    expect(getByRole("button", { name: "Archives 2" })).toBeInTheDocument();
    expect(getByText("3 tools · 2 groups")).toBeInTheDocument();
  });

  it("leaves the X-Ray heading out when the chosen group has no X-Ray tool", async () => {
    const { getByRole, queryByTestId } = renderHome();

    await userEvent.click(getByRole("button", { name: "Archives 2" }));

    expect(queryByTestId("home-xray-heading")).not.toBeInTheDocument();
  });

  it.each<TCatalogView>(["rows", "grid"])("returns to All when a selected group disappears in %s", async (view) => {
    const container: Container = mockContainer();
    const settings: SettingsService = container.get(SettingsService);
    const tools: Array<IToolDescriptor> = TOOLS.map((tool) =>
      tool.group === EToolGroupId.SPAWNS ? { ...tool, status: EToolStatus.PLANNED } : tool
    );

    settings.setCatalogView(view);

    const { getByLabelText, getByRole, getByTestId, getByText, queryByRole } = renderWithProviders(
      <HomeScreen tools={tools} groups={GROUPS} />,
      { container }
    );

    await userEvent.click(getByRole("button", { name: "Spawns 1" }));
    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("editor");

    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Spawn editor"]);

    act(() => settings.setDevModeEnabled(false));

    expect(getByRole("button", { name: "All 1" })).toHaveAttribute("aria-pressed", "true");
    expect(queryByRole("button", { name: "Spawns 1" })).not.toBeInTheDocument();
    expect(getByLabelText("Search tools")).toHaveValue("editor");
    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Archives editor"]);
    expect(getByText("1 tool · 1 group")).toBeInTheDocument();

    act(() => settings.setDevModeEnabled(true));

    expect(getByRole("button", { name: "All 3" })).toHaveAttribute("aria-pressed", "true");
    expect(getByRole("button", { name: "Spawns 1" })).toHaveAttribute("aria-pressed", "false");
    expect(getByRole("button", { name: "Archives 2" })).toBeInTheDocument();
    expect(getByLabelText("Search tools")).toHaveValue("editor");
    expect(getByText("2 matches")).toBeInTheDocument();
    expect(getByText("3 tools · 2 groups")).toBeInTheDocument();
  });

  it("preserves an available group and excludes planned search results when dev mode changes", async () => {
    const container: Container = mockContainer();
    const settings: SettingsService = container.get(SettingsService);
    const { getByLabelText, getByRole, getByText, queryByRole } = renderWithProviders(
      <HomeScreen tools={TOOLS} groups={GROUPS} />,
      { container }
    );

    await userEvent.click(getByRole("button", { name: "Archives 2" }));
    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("packer");

    expect(getByRole("button", { name: "Archives packer" })).toBeInTheDocument();

    act(() => settings.setDevModeEnabled(false));

    expect(getByRole("button", { name: "Archives 1" })).toHaveAttribute("aria-pressed", "true");
    expect(getByRole("button", { name: "All 2" })).toHaveAttribute("aria-pressed", "false");
    expect(getByLabelText("Search tools")).toHaveValue("packer");
    expect(getByText("1 tool")).toBeInTheDocument();
    expect(getByText("No tools match")).toBeInTheDocument();
    expect(queryByRole("button", { name: "Archives packer" })).not.toBeInTheDocument();

    act(() => settings.setDevModeEnabled(true));

    expect(getByRole("button", { name: "Archives 2" })).toHaveAttribute("aria-pressed", "true");
    expect(getByRole("button", { name: "Archives packer" })).toBeInTheDocument();
    expect(getByText("2 tools")).toBeInTheDocument();
  });

  it("packs the caller's catalog in stable group order", () => {
    const { getByTestId, getByText } = renderHome();

    expect(getByText("Archives editor")).toBeInTheDocument();
    expect(getByText("Spawn editor")).toBeInTheDocument();
    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Archives editor", "Archives packer", "Spawn editor"]);
  });

  it("calls the listed capabilities tools, which is what the rest of the page has always called them", () => {
    const { getByRole } = renderHome();

    expect(getByRole("heading", { level: 1 })).toHaveTextContent("Tools");
  });

  it("summarizes the available tools and groups without a readiness count", () => {
    const { getByText } = renderHome();

    expect(getByText("3 tools · 2 groups")).toBeInTheDocument();
  });

  it("counts the group it was narrowed to rather than the catalog it came from", async () => {
    const { getByRole, getByText } = renderHome();

    await userEvent.click(getByRole("button", { name: "Archives 2" }));

    // The chosen chip already names the group, so the summary leaves the group count out.
    expect(getByText("2 tools")).toBeInTheDocument();
  });

  it("heads each group's run of cards, so the taxonomy is visible without reading colours", async () => {
    const { getAllByRole, getByRole } = renderHome();

    await userEvent.click(getByRole("button", { name: "Grid view" }));

    expect(getAllByRole("heading", { level: 2 }).map((heading: HTMLElement) => heading.textContent)).toEqual([
      "Archives",
      "X-Ray",
      "Spawns",
    ]);
  });

  it("drops the sections while searching and ranks what is left", async () => {
    const { getByLabelText, getByText, queryByRole, queryByText } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("spawn");

    expect(getByText("1 match")).toBeInTheDocument();
    expect(getByText("Spawn editor")).toBeInTheDocument();
    expect(queryByText("Archives editor")).not.toBeInTheDocument();
    expect(queryByRole("heading", { level: 2 })).not.toBeInTheDocument();
  });

  it("names the group on a result card, which no heading is left to say", async () => {
    const { getByLabelText, getByRole, getByTestId } = renderHome();

    await userEvent.click(getByRole("button", { name: "Grid view" }));
    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("spawn");

    expect(within(getByTestId("home-catalog")).getByText("Spawns")).toBeInTheDocument();
  });

  it("matches a group name that no label of its own mentions", async () => {
    const { getByLabelText, getByText, queryByText } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("spawns");

    expect(getByText("Spawn editor")).toBeInTheDocument();
    expect(queryByText("Archives editor")).not.toBeInTheDocument();
  });

  it("says so rather than showing an empty grid when nothing matches", async () => {
    const { getByLabelText, getByText } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("nothing-here");

    expect(getByText("No tools match")).toBeInTheDocument();
    expect(getByText('Nothing in the catalog matches "nothing-here".')).toBeInTheDocument();
  });

  it("offers a way out of a search that found nothing", async () => {
    const { getByLabelText, getByRole, getByText } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("nothing-here");
    await userEvent.click(getByRole("button", { name: "Clear search" }));

    expect(getByText("Spawn editor")).toBeInTheDocument();
    expect(getByLabelText("Search tools")).toHaveValue("");
  });

  it("narrows to one group by chip, and the same chip lets go again", async () => {
    const { getByRole, getByText, queryByText } = renderHome();

    await userEvent.click(getByRole("button", { name: "Archives 2" }));

    expect(getByText("Archives editor")).toBeInTheDocument();
    expect(queryByText("Spawn editor")).not.toBeInTheDocument();

    await userEvent.click(getByRole("button", { name: "Archives 2" }));

    expect(getByText("Spawn editor")).toBeInTheDocument();
  });

  it("scopes a search to the chosen group rather than replacing it", async () => {
    const { getByLabelText, getByRole, getByText, queryByText } = renderHome();

    await userEvent.click(getByRole("button", { name: "Archives 2" }));
    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("editor");

    expect(getByText("Archives editor")).toBeInTheDocument();
    expect(queryByText("Spawn editor")).not.toBeInTheDocument();
  });

  it("takes the caret when the search command runs", () => {
    const container: Container = mockContainer();

    const { getByLabelText } = renderWithProviders(<HomeScreen tools={TOOLS} groups={GROUPS} />, { container });

    // The chord itself is tested with the keymap.
    act(() => void container.get(KeybindCommandsService).execute(FOCUS_SEARCH_KEYBIND_COMMAND));

    expect(getByLabelText("Search tools")).toHaveFocus();
  });

  it("releases the caret on Escape, keeping the query it was given", () => {
    const container: Container = mockContainer();
    const { getByLabelText } = renderWithProviders(<HomeScreen tools={TOOLS} groups={GROUPS} />, { container });
    const field: HTMLElement = getByLabelText("Search tools");

    act(() => void container.get(KeybindCommandsService).execute(FOCUS_SEARCH_KEYBIND_COMMAND));

    expect(field).toHaveFocus();

    fireEvent.change(field, { target: { value: "editor" } });
    fireEvent.keyDown(field, { key: "Escape" });

    expect(field).not.toHaveFocus();
    expect(field).toHaveValue("editor");
  });

  it("opens on the dense rows, so the whole catalog is readable before anything is chosen", () => {
    const { getByRole } = renderHome();

    expect(getByRole("list", { name: "Tools" })).toBeInTheDocument();
  });

  it("takes the view it was left in", () => {
    setLocalStorageValue("xrf.preference.catalog-view", "grid");

    const { queryByRole } = renderHome();

    expect(queryByRole("list", { name: "Tools" })).not.toBeInTheDocument();
  });

  it("falls back to the dense rows for a view it does not recognise", () => {
    setLocalStorageValue("xrf.preference.catalog-view", "spreadsheet");

    const { getByRole } = renderHome();

    expect(getByRole("list", { name: "Tools" })).toBeInTheDocument();
  });

  it("breaks the list where the group changes, rather than repeating it down a column", () => {
    const { getAllByRole } = renderHome();

    expect(getAllByRole("heading", { level: 2 }).map((heading: HTMLElement) => heading.textContent)).toEqual([
      "Archives",
      "X-Ray",
      "Spawns",
    ]);
  });

  it("names the group on a row only once the separators are gone", async () => {
    const { getByLabelText, getByTestId } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("spawn");

    const catalog = getByTestId("home-catalog");

    expect(within(catalog).queryByRole("heading", { level: 2 })).not.toBeInTheDocument();
    expect(within(catalog).getByText("Spawns")).toBeInTheDocument();
  });

  it("keeps drawing rows once a search narrows them", async () => {
    const { getByLabelText, getByRole, getByTestId } = renderHome();

    await userEvent.click(getByLabelText("Search tools"));
    await userEvent.paste("spawn");

    expect(getByRole("list", { name: "Tools" })).toBeInTheDocument();
    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Spawn editor"]);
  });

  it("swaps the body for the card grid, and remembers being asked", async () => {
    const { getByRole, getByTestId, queryByRole } = renderHome();

    await userEvent.click(getByRole("button", { name: "Grid view" }));

    expect(queryByRole("list", { name: "Tools" })).not.toBeInTheDocument();
    expect(getLocalStorageValue("xrf.preference.catalog-view")).toBe("grid");
    expect(getToolNames(getByTestId("home-catalog"))).toEqual(["Archives editor", "Archives packer", "Spawn editor"]);
  });

  it("goes back to the rows, leaving nothing of the grid behind", async () => {
    const { getByRole } = renderHome();

    await userEvent.click(getByRole("button", { name: "Grid view" }));
    await userEvent.click(getByRole("button", { name: "Row view" }));

    expect(getByRole("list", { name: "Tools" })).toBeInTheDocument();
    expect(getLocalStorageValue("xrf.preference.catalog-view")).toBe("rows");
  });
});
