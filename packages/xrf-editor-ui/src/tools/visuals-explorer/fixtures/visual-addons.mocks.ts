import { EWeaponAddonStatus, WEAPON_ADDON_KINDS, WeaponAddonKind, WeaponAddonSlot } from "@xrf/ipc/types/xrf-weapon";

/**
 * Creates the slot of an attachable addon, shown by the first bone of its kind.
 *
 * @param kind - Addon kind.
 * @param overrides - Fields to change.
 * @returns The slot, as the backend reports it.
 */
export function mockWeaponAddonSlot(
  kind: WeaponAddonKind,
  overrides: Partial<Omit<WeaponAddonSlot, "kind">> = {}
): WeaponAddonSlot {
  const [name] = WEAPON_ADDON_KINDS.filter((it) => it.kind === kind).flatMap((it) => it.bones);

  return {
    addons: [],
    bones: [{ isShownBare: false, isShownFitted: true, name }],
    kind,
    status: EWeaponAddonStatus.ATTACHABLE,
    ...overrides,
  };
}
