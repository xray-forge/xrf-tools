import { describe, expect, it } from "@jest/globals";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { ITreeNode } from "@xrf/ui/tree";

import { toBoneTree } from "@/core/visuals/components/panels/VisualBonesPanel/VisualBonesPanel.utils";

function print(node: ITreeNode<VisualBone>): string {
  return node.children?.length ? `${node.id}(${node.children.map(print).join(" ")})` : node.id;
}

function toOutline(bones: Record<string, string>): string {
  return toBoneTree(Object.entries(bones).map(([name, parent]) => ({ name, parent }) as VisualBone))
    .map(print)
    .join(" ");
}

describe("toBoneTree", () => {
  it("roots a bone whose parent is missing", () => {
    expect(toOutline({ root: "", spine: "root", head: "spine", stray: "gone" })).toBe("root(spine(head)) stray");
  });

  it("keeps every bone of a loop, rooting the one that closes it", () => {
    expect(toOutline({ self: "self" })).toBe("self");
    expect(toOutline({ a: "b", b: "a", tail: "a" })).toBe("b(a(tail))");
    expect(toOutline({ a: "c", b: "a", c: "b" })).toBe("c(a(b))");
  });
});
