// Auto-generated rust bindings. Do not edit it manually.

import { Vector2d } from "#/types/xrf-math";

/** Every addon kind, in the order the engine sets their bones. */
export const WEAPON_ADDON_KINDS: Array<WeaponAddonKindEntry> = [
  { bones: ["wpn_scope"], kind: "scope", label: "Scope" },
  { bones: ["wpn_silencer"], kind: "silencer", label: "Silencer" },
  { bones: ["wpn_launcher", "wpn_grenade_launcher"], kind: "grenadeLauncher", label: "Grenade launcher" },
];

/** An addon item that fits a weapon. */
export type WeaponAddon = {
  /** Section of the item (`scope_name`, `silencer_name`, `grenade_launcher_name`). */
  section: string;
  /** Offset of the addon's icon from the top-left corner of the weapon's icon, in inventory cells. */
  offset: Vector2d;
};

/** Bone of a weapon's model that an addon shows or hides, with every bone under it. */
export type WeaponAddonBone = {
  name: string;
  /** Whether the bone is shown with the addon fitted; false for an addon drawn as its own model. */
  isShownFitted: boolean;
  /** Whether the bone is shown without the addon, such as iron sights that a scope replaces. */
  isShownBare: boolean;
};

/** Kind of a weapon addon; a weapon carries at most one of each. */
export enum EWeaponAddonKind {
  SCOPE = "scope",
  SILENCER = "silencer",
  GRENADE_LAUNCHER = "grenadeLauncher",
}

/** Every `EWeaponAddonKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WeaponAddonKind = `${EWeaponAddonKind}`;

/** Addon kind table row, with the display name and the model's bones. */
export type WeaponAddonKindEntry = {
  kind: WeaponAddonKind;
  label: string;
  /** Bones the engine looks the addon up by; a model has at most one of them. */
  bones: Array<string>;
};

/** Addons of one kind that a weapon takes. */
export type WeaponAddonSlot = {
  kind: WeaponAddonKind;
  status: WeaponAddonStatus;
  /** Fitting items in config order; empty unless the status is [`WeaponAddonStatus::Attachable`]. */
  addons: Array<WeaponAddon>;
  /** Bones the addon shows or hides; the model may lack them. */
  bones: Array<WeaponAddonBone>;
};

/** Support of a weapon for one addon kind (`ALife::EWeaponAddonStatus`). */
export enum EWeaponAddonStatus {
  /** None fits (`eAddonDisabled`, 0). */
  DISABLED = "disabled",
  /** Built in (`eAddonPermanent`, 1). */
  PERMANENT = "permanent",
  /** Fits when attached (`eAddonAttachable`, 2). */
  ATTACHABLE = "attachable",
}

/** Every `EWeaponAddonStatus` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WeaponAddonStatus = `${EWeaponAddonStatus}`;

/** Addons a weapon takes, as `CWeapon::Load` reads them. */
export type WeaponAddons = {
  /** One slot per kind, in the order of [`WEAPON_ADDON_KINDS`](crate::WEAPON_ADDON_KINDS). */
  slots: Array<WeaponAddonSlot>;
};
