import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { Maybe } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

/**
 * Skeleton node, mutable while the hierarchy is assembled.
 */
interface IBoneTreeNode extends ITreeNode<VisualBone> {
  payload: VisualBone;
  children: Array<IBoneTreeNode>;
}

/**
 * Builds the skeleton tree from parent names, with the bone name as the node id.
 *
 * OGF stores the hierarchy by name. A bone whose parent is missing, or is the bone itself, becomes a root, so a
 * malformed skeleton can still be inspected. Bones that form a longer loop are left out.
 *
 * @param bones - Bones in file order.
 * @returns Root bones with their descendants.
 */
export function toBoneTree(bones: Array<VisualBone>): Array<ITreeNode<VisualBone>> {
  const nodes: Map<string, IBoneTreeNode> = new Map(
    bones.map((bone: VisualBone) => [bone.name, { id: bone.name, label: bone.name, payload: bone, children: [] }])
  );
  const roots: Array<IBoneTreeNode> = [];

  for (const bone of bones) {
    const node: IBoneTreeNode = nodes.get(bone.name) as IBoneTreeNode;
    const parent: Maybe<IBoneTreeNode> = bone.parent === bone.name ? null : nodes.get(bone.parent);

    if (parent) {
      parent.children.push(node);
    } else {
      roots.push(node);
    }
  }

  return roots;
}
