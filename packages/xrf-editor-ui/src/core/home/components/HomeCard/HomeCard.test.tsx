import { describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";

import { EToolGroupId, EToolId, EToolStatus, EToolTag, IToolDescriptor, IToolGroup } from "@/core/routing/tool";
import { createToolDescriptor } from "@/core/routing/tool-descriptor";
import { renderWithProviders } from "@/fixtures/utils/render";

import { HomeCard } from "./HomeCard";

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

describe("HomeCard", () => {
  it("shows the tag of a tool that has one, and nothing for a tool without", () => {
    const { queryByText, rerender } = renderWithProviders(
      <HomeCard tool={mockTool({ tag: EToolTag.XRAY })} group={GROUP} onOpen={jest.fn()} />
    );

    expect(queryByText("X-Ray")).toBeInTheDocument();

    rerender(<HomeCard tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(queryByText("X-Ray")).not.toBeInTheDocument();
  });

  it("still opens after hover and focus encounter a failed preload", async () => {
    const load = jest.fn(async () => {
      throw new Error("Runtime unavailable");
    });
    const tool = createToolDescriptor(mockTool(), { load });
    const onOpen = jest.fn();
    const { getByRole } = renderWithProviders(<HomeCard tool={tool} group={GROUP} onOpen={onOpen} />);

    await userEvent.hover(getByRole("button"));
    await userEvent.tab();
    await userEvent.keyboard("{Enter}");

    expect(load).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledWith(tool);
  });

  it("warms the chunk when the pointer arrives, before any click", async () => {
    const preload = jest.fn(async () => {});

    const { getByRole } = renderWithProviders(
      <HomeCard tool={mockTool({ preload })} group={GROUP} onOpen={jest.fn()} />
    );

    await userEvent.hover(getByRole("button"));

    expect(preload).toHaveBeenCalledTimes(1);
  });

  it("warms on keyboard focus too, so the mouse is not the only way in", async () => {
    const preload = jest.fn(async () => {});

    const { getByRole } = renderWithProviders(
      <HomeCard tool={mockTool({ preload })} group={GROUP} onOpen={jest.fn()} />
    );

    await userEvent.tab();

    expect(getByRole("button")).toHaveFocus();
    expect(preload).toHaveBeenCalled();
  });

  it("opens a planned tool like any other, badged rather than barred", async () => {
    const onOpen = jest.fn();

    const { getByRole, getByText } = renderWithProviders(
      <HomeCard tool={mockTool({ status: EToolStatus.PLANNED })} group={GROUP} onOpen={onOpen} />
    );

    await userEvent.click(getByRole("button", { name: "Spawn editor" }));

    expect(getByText("Planned")).toBeInTheDocument();
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("survives a statically imported tool, which has nothing to warm", async () => {
    const { getByRole } = renderWithProviders(<HomeCard tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    await userEvent.hover(getByRole("button"));

    expect(getByRole("button")).toBeInTheDocument();
  });

  it("still opens on click", async () => {
    const onOpen = jest.fn();

    const { getByRole } = renderWithProviders(<HomeCard tool={mockTool()} group={GROUP} onOpen={onOpen} />);

    await userEvent.click(getByRole("button"));

    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("says nothing about the group while a section heading above it does", () => {
    const { queryByText } = renderWithProviders(<HomeCard tool={mockTool()} group={GROUP} onOpen={jest.fn()} />);

    expect(queryByText("Spawns")).not.toBeInTheDocument();
  });

  it("names its group where the heading is gone, which is every search result", () => {
    const { getByText } = renderWithProviders(
      <HomeCard tool={mockTool()} group={GROUP} isGroupNamed onOpen={jest.fn()} />
    );

    expect(getByText("Spawns")).toBeInTheDocument();
  });
});
