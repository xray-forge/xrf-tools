import { describe, expect, it } from "@jest/globals";
import { ITreeNode } from "@xrf/ui/tree";

import { getMotionNodeName, groupMotionNames, listMotionGroupIds, toMotionNodeId } from "./motion-groups";

describe("groupMotionNames", () => {
  it("gathers a family under the token its names start with, counted", () => {
    const nodes: Array<ITreeNode<string>> = groupMotionNames([
      "norm_torso_0_aim_0",
      "norm_torso_0_aim_1",
      "cr_idle_0",
      "cr_idle_1",
    ]);

    expect(nodes.map((node: ITreeNode<string>) => node.label)).toEqual(["cr (2)", "norm (2)"]);
    expect(nodes[1].children?.map((child: ITreeNode<string>) => child.label)).toEqual([
      "norm_torso_0_aim_0",
      "norm_torso_0_aim_1",
    ]);
  });

  it("keeps a family in the order the backend listed it, since the names carry runs", () => {
    // Sorted by name, `_10` would come before `_2` and break the numbered runs.
    const nodes: Array<ITreeNode<string>> = groupMotionNames(["norm_2", "norm_10", "norm_1"]);

    expect(nodes[0].children?.map((child: ITreeNode<string>) => child.label)).toEqual(["norm_2", "norm_10", "norm_1"]);
  });

  it("leaves a token holding one name as a row rather than a family of one", () => {
    // A group around a single motion would only add a click.
    const nodes: Array<ITreeNode<string>> = groupMotionNames(["ragdoll_0", "ragdoll_1", "$editor"]);

    expect(nodes[0]).toMatchObject({ id: toMotionNodeId("$editor"), label: "$editor", payload: "$editor" });
    expect(nodes[0].children).toBeUndefined();
    expect(nodes[1].label).toBe("ragdoll (2)");
  });

  it("cannot confuse a family with a motion spelled the same way", () => {
    const nodes: Array<ITreeNode<string>> = groupMotionNames(["idle", "idle_0", "idle_1"]);

    expect(new Set(nodes.map((node: ITreeNode<string>) => node.id)).size).toBe(nodes.length);
    expect(getMotionNodeName(nodes[0].id)).toBeNull();
  });

  it("names only the families a filter left, which is what a match expands", () => {
    const nodes: Array<ITreeNode<string>> = groupMotionNames(["cr_idle_0", "cr_idle_1", "$editor"]);

    expect(listMotionGroupIds(nodes)).toEqual([nodes[1].id]);
  });
});
