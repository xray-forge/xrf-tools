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

/**
 * Addon that can be fitted to the weapon on screen.
 */
export interface IVisualAddon {
  slot: WeaponAddonSlot;
  label: string;
  isFitted: boolean;
}

/**
 * Returns the hidden bones after an addon is fitted or taken off.
 *
 * @param hidden - Names of the bones hidden now.
 * @param slot - Slot of the addon.
 * @param isFitted - Whether to fit the addon.
 * @returns Names of the bones to hide.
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
 * Returns the bones hidden on a weapon with nothing attached, which still shows its built-in addons.
 *
 * @param addons - Addons of the weapon, or null for an item that is not a weapon.
 * @returns Names of the bones to hide.
 */
export function selectBareBones(addons: Nullable<WeaponAddons>): ReadonlySet<string> {
  return (addons?.slots ?? EMPTY_ARRAY).reduce(
    (hidden: ReadonlySet<string>, slot: WeaponAddonSlot) =>
      selectFittedBones(hidden, slot, slot.status === EWeaponAddonStatus.PERMANENT),
    EMPTY_SET
  );
}

/**
 * Lists the attachable addons that a weapon's model has bones for.
 *
 * @param addons - Addons of the weapon.
 * @param bones - Bones of its model.
 * @param hidden - Names of the bones hidden now.
 * @returns The addons, in engine order.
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
