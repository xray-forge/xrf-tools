import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { WEAPON_ADDON_KINDS, WeaponAddonKindEntry } from "@xrf/ipc/types/xrf-weapon";
import { Optional } from "@xrf/types";

/** Every bone a weapon's addon hangs from, which the engine hides while the addon is not attached. */
const ADDON_BONE_NAMES: ReadonlyArray<string> = WEAPON_ADDON_KINDS.flatMap((it: WeaponAddonKindEntry) => it.bones);

/**
 * How many bones the engine's visibility mask reaches.
 *
 * `visimask` is a `Flags64` indexed by bone id (`xray-16/src/Layers/xrRender/SkeletonCustom.cpp:494`), so a skeleton
 * with more bones than this has some the engine cannot hide at all - hiding one of those is a viewer-only state.
 */
export const VISIBILITY_MASK_BONES: number = 64;

/**
 * Every bone a hidden selection covers, as indices into the bone list.
 *
 * Hiding is inherited, because the engine hides recursively: a scope bone that carries a lens bone hides both, and
 * leaving the child behind would strand it in mid air. Resolved by parent **name** rather than by `parentIndex`, which
 * is the rule the bone tree already follows - ogf stores the hierarchy as names, and a bone naming a parent the file
 * does not contain is a root.
 *
 * @param bones - Bones as the visual lists them, each naming its parent.
 * @param hidden - Bone names the viewer is hiding.
 * @returns Indices of every bone that should be posed as hidden.
 */
export function selectHiddenBoneIndices(bones: Array<VisualBone>, hidden: ReadonlySet<string>): Set<number> {
  const indices: Set<number> = new Set();

  if (!hidden.size) {
    return indices;
  }

  const byName: Map<string, number> = new Map(bones.map((bone: VisualBone, index: number) => [bone.name, index]));

  for (let index: number = 0; index < bones.length; index += 1) {
    // A malformed skeleton can name itself or close a loop, so the walk stops on a bone it has already passed rather
    // than trusting the file to be a tree.
    const walked: Set<string> = new Set();

    let cursor: Optional<VisualBone> = bones[index];

    while (cursor && !walked.has(cursor.name)) {
      if (hidden.has(cursor.name)) {
        indices.add(index);

        break;
      }

      walked.add(cursor.name);

      const parent: Optional<number> = byName.get(cursor.parent);

      cursor = parent === undefined ? undefined : bones[parent];
    }
  }

  return indices;
}

/**
 * The addon bones this visual actually carries, in engine order.
 *
 * @param bones - Bones as the visual lists them.
 * @returns Their names.
 */
export function selectAddonBones(bones: Array<VisualBone>): Array<string> {
  const present: Set<string> = new Set(bones.map((bone: VisualBone) => bone.name));

  return ADDON_BONE_NAMES.filter((name: string) => present.has(name));
}
