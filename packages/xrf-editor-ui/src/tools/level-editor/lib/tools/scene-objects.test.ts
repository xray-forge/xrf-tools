import { describe, expect, it } from "@jest/globals";
import { ESceneToolKind, SceneObjectToolOutline } from "@xrf/ipc/types/xrf-editor-levels";

import { mockSceneObject, mockSceneObjectTool } from "@/tools/level-editor/fixtures/scene.mocks";
import { findSceneObject } from "@/tools/level-editor/lib/tools/scene-objects";

describe("findSceneObject", () => {
  const tools: Array<SceneObjectToolOutline> = [
    mockSceneObjectTool(ESceneToolKind.GLOW, []),
    mockSceneObjectTool(ESceneToolKind.LIGHT, [
      mockSceneObject({ id: { index: 3, tool: ESceneToolKind.LIGHT }, name: "light_0003" }),
    ]),
  ];

  it("finds an object by its tool and index", () => {
    expect(findSceneObject(tools, { index: 3, tool: ESceneToolKind.LIGHT })).toBe(tools[1]?.objects[0]);
    expect(findSceneObject(tools, { index: 3, tool: ESceneToolKind.LIGHT })?.name).toBe("light_0003");
  });

  it("finds nothing for an index its tool does not hold, or a tool not listed", () => {
    expect(findSceneObject(tools, { index: 4, tool: ESceneToolKind.LIGHT })).toBeNull();
    expect(findSceneObject(tools, { index: 3, tool: ESceneToolKind.GLOW })).toBeNull();
    expect(findSceneObject(tools, { index: 3, tool: ESceneToolKind.WAY })).toBeNull();
  });
});
