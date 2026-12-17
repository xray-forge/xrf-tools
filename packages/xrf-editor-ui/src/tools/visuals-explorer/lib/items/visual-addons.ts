import { EMPTY_ARRAY, EMPTY_SET } from "@xrf/collections";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import {
  EWeaponAddonStatus,
  WEAPON_ADDON_KINDS,
  WeaponAddonBone,
  WeaponAddonKindEntry,
  WeaponAddons,
  WeaponAddonSlot,
} from "@xrf/ipc/types/xrf-weapon";
import { Nullable } from "@xrf/types";

/** An addon the weapon on screen can be shown with or without. */
export interface IVisualAddon {
  slot: WeaponAddonSlot;
  label: string;
  isFitted: boolean;
}

/**
 * @param hidden - Names of the bones hidden now.
 * @param slot - Addon to fit or take off.
 * @param isFitted - Whether the weapon is to have it.
 * @returns Names of the bones to hide for that.
 */
export function selectFittedBones(
  hidden: ReadonlySet<string>,
  slot: WeaponAddonSlot,
  isFitted: boolean
): ReadonlySet<string> {
  const next: Set<string> = new Set(hidden);

  for (const bone of slot.bones) {
    if (isFitted ? bone.isShownFitted : bone.isShownBare) {
      next.delete(bone.name);
    } else {
      next.add(bone.name);
    }
  }

  return next;
}

/**
 * @param addons - What a weapon takes, or none for an item that is no weapon.
 * @returns Names of the bones hidden on it with nothing attached, so only built in addons are shown.
 */
export function selectBareBones(addons: Nullable<WeaponAddons>): ReadonlySet<string> {
  return (addons?.slots ?? EMPTY_ARRAY).reduce(
    (hidden: ReadonlySet<string>, slot: WeaponAddonSlot) =>
      selectFittedBones(hidden, slot, slot.status === EWeaponAddonStatus.PERMANENT),
    EMPTY_SET
  );
}

/**
 * @param addons - What the weapon takes.
 * @param bones - Bones of its model.
 * @param hidden - Names of the bones hidden now.
 * @returns The attachable addons its model has a part for, in the engine's order.
 */
export function listVisualAddons(
  addons: WeaponAddons,
  bones: ReadonlyArray<VisualBone>,
  hidden: ReadonlySet<string>
): Array<IVisualAddon> {
  const present: ReadonlySet<string> = new Set(bones.map((bone: VisualBone) => bone.name));

  return WEAPON_ADDON_KINDS.flatMap(({ kind, label }: WeaponAddonKindEntry): Array<IVisualAddon> =>
    addons.slots
      .filter((slot: WeaponAddonSlot) => slot.kind === kind && slot.status === EWeaponAddonStatus.ATTACHABLE)
      .flatMap((slot: WeaponAddonSlot): Array<IVisualAddon> => {
        const telling: Array<WeaponAddonBone> = slot.bones.filter(
          (bone: WeaponAddonBone) => present.has(bone.name) && bone.isShownFitted !== bone.isShownBare
        );

        return telling.length
          ? [{ isFitted: telling.every((bone) => hidden.has(bone.name) !== bone.isShownFitted), label, slot }]
          : [];
      })
  );
}
