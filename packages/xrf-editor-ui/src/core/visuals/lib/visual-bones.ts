import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { WEAPON_ADDON_KINDS, WeaponAddonKindEntry } from "@xrf/ipc/types/xrf-weapon";
import { Optional } from "@xrf/types";

/**
 * Names of the bones that weapon addons hang from, which the engine hides while the addon is not attached.
 */
const ADDON_BONE_NAMES: ReadonlyArray<string> = WEAPON_ADDON_KINDS.flatMap((it: WeaponAddonKindEntry) => it.bones);

/**
 * Number of bones the engine's visibility mask covers.
 *
 * The mask, `visimask`, is a `Flags64` indexed by bone id, so the engine cannot hide a bone past it. Only the viewer
 * can.
 */
export const VISIBILITY_MASK_BONES: number = 64;

/**
 * Finds every bone a hidden selection covers, including the descendants, as the engine hides bones recursively.
 *
 * Parents are resolved by name, as in the bone tree. A bone whose parent is not in the file is a root.
 *
 * @param bones - Bones of the visual.
 * @param hidden - Names of the bones to hide.
 * @returns Indices of the hidden bones in `bones`.
 */
export function selectHiddenBoneIndices(bones: Array<VisualBone>, hidden: ReadonlySet<string>): Set<number> {
  const indices: Set<number> = new Set();

  if (!hidden.size) {
    return indices;
  }

  const byName: Map<string, number> = new Map(bones.map((bone: VisualBone, index: number) => [bone.name, index]));

  for (let index: number = 0; index < bones.length; index += 1) {
    // A malformed skeleton can contain a loop, so the walk stops at a bone it already passed.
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
 * Lists the weapon addon bones of a visual, in engine order.
 *
 * @param bones - Bones of the visual.
 * @returns Names of the bones present.
 */
export function selectAddonBones(bones: Array<VisualBone>): Array<string> {
  const present: Set<string> = new Set(bones.map((bone: VisualBone) => bone.name));

  return ADDON_BONE_NAMES.filter((name: string) => present.has(name));
}
