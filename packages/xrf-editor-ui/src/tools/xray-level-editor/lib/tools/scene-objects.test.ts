import { describe, expect, it } from "@jest/globals";
import { ESceneToolKind, SceneObjectToolOutline } from "@xrf/ipc/types/xrf-editor-levels";

import { mockSceneObject, mockSceneObjectTool } from "@/tools/xray-level-editor/fixtures/scene.mocks";
import { findSceneObject } from "@/tools/xray-level-editor/lib/tools/scene-objects";

describe("findSceneObject", () => {
  const tools: Array<SceneObjectToolOutline> = [
    mockSceneObjectTool(ESceneToolKind.GLOW, []),
    mockSceneObjectTool(
      ESceneToolKind.LIGHT,
      [0, 1].map((index: number) =>
        mockSceneObject({ id: { index, tool: ESceneToolKind.LIGHT }, name: `light_000${index}` })
      )
    ),
  ];

  it("finds an object by its tool and its index, its place among the tool's objects", () => {
    expect(findSceneObject(tools, { index: 1, tool: ESceneToolKind.LIGHT })).toBe(tools[1]?.objects[1]);
    expect(findSceneObject(tools, { index: 1, tool: ESceneToolKind.LIGHT })?.name).toBe("light_0001");
  });

  it("finds nothing for an index its tool does not hold, or a tool not listed", () => {
    expect(findSceneObject(tools, { index: 2, tool: ESceneToolKind.LIGHT })).toBeNull();
    expect(findSceneObject(tools, { index: 0, tool: ESceneToolKind.GLOW })).toBeNull();
    expect(findSceneObject(tools, { index: 0, tool: ESceneToolKind.WAY })).toBeNull();
  });
});
