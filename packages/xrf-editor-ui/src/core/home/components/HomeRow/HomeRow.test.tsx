import { describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor, IToolGroup } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";
import { renderWithProviders } from "@/fixtures/utils/render";

import { HomeRow } from "./HomeRow";

function mockTool(overrides: Partial<IToolDescriptor> = {}): IToolDescriptor {
  return {
    Component: () => null,
    description: "Browse and edit a packed spawn file",
    group: EToolGroupId.SPAWNS,
    icon: <span />,
    id: EToolId.XRAY_SPAWN_EDITOR,
    label: "Spawn editor",
    path: "/xray-spawn-editor",
    status: EToolStatus.READY,
    ...overrides,
  };
}

const GROUP: IToolGroup = {
  accent: { light: "#677516", dark: "#afcb54" },
  id: EToolGroupId.SPAWNS,
  icon: <span />,
  label: "Spawns",
};

describe("HomeRow", () => {
  it("shows the tag of a tool that has one, and nothing for a tool without", () => {
    const { queryByText, rerender } = renderWithProviders(
      <HomeRow tool={mockTool({ tag: EToolTag.XRAY })} group={GROUP} onOpen={jest.fn()} />
    );

    expect(queryByText("X-Ray")).toBeInTheDocument();

    rerender(<HomeRow tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(queryByText("X-Ray")).not.toBeInTheDocument();
  });

  it("still opens after hover and focus encounter a failed preload", async () => {
    const load = jest.fn(async () => {
      throw new Error("Runtime unavailable");
    });
    const tool = createToolDescriptor(mockTool(), { load });
    const onOpen = jest.fn();
    const { getByRole } = renderWithProviders(<HomeRow tool={tool} group={GROUP} onOpen={onOpen} />);

    await userEvent.hover(getByRole("button"));
    await userEvent.tab();
    await userEvent.keyboard("{Enter}");

    expect(load).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledWith(tool);
  });

  it("carries the tool and what it does", () => {
    const { getByText } = renderWithProviders(<HomeRow tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(getByText("Spawn editor")).toBeInTheDocument();
    expect(getByText("Browse and edit a packed spawn file")).toBeInTheDocument();
  });

  it("says nothing about the group while a separator above the run does", () => {
    const { queryByText } = renderWithProviders(<HomeRow tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(queryByText("Spawns")).not.toBeInTheDocument();
  });

  it("names its group where the run is gone, which is every search result", () => {
    const { getByText } = renderWithProviders(
      <HomeRow tool={mockTool()} group={GROUP} isGroupNamed onOpen={jest.fn()} />
    );

    expect(getByText("Spawns")).toBeInTheDocument();
  });

  it("is one control rather than a row containing one, so the whole row answers the keyboard", async () => {
    const onOpen = jest.fn();

    const { getByRole } = renderWithProviders(<HomeRow tool={mockTool()} group={GROUP} onOpen={onOpen} />);

    await userEvent.tab();

    expect(getByRole("button", { name: "Spawn editor" })).toHaveFocus();

    await userEvent.keyboard("{Enter}");

    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("opens once on click, not once per nested handler", async () => {
    const onOpen = jest.fn();

    const { getByRole } = renderWithProviders(<HomeRow tool={mockTool()} group={GROUP} onOpen={onOpen} />);

    await userEvent.click(getByRole("button", { name: "Spawn editor" }));

    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("warms the chunk when the pointer arrives, before any click", async () => {
    const preload = jest.fn(async () => {});

    const { getByRole } = renderWithProviders(
      <HomeRow tool={mockTool({ preload })} group={GROUP} onOpen={jest.fn()} />
    );

    await userEvent.hover(getByRole("button", { name: "Spawn editor" }));

    expect(preload).toHaveBeenCalledTimes(1);
  });

  it("opens a planned tool like any other, badged rather than barred", async () => {
    const onOpen = jest.fn();

    const { getByRole, getByText } = renderWithProviders(
      <HomeRow tool={mockTool({ status: EToolStatus.PLANNED })} group={GROUP} onOpen={onOpen} />
    );

    await userEvent.click(getByRole("button", { name: "Spawn editor" }));

    expect(getByText("Planned")).toBeInTheDocument();
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("says nothing about status for a tool that is simply ready", () => {
    const { queryByText } = renderWithProviders(<HomeRow tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(queryByText("Planned")).not.toBeInTheDocument();
  });
});
