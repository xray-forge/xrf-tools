// Auto-generated rust bindings. Do not edit it manually.

import { Vector2d } from "#/types/xrf-math";

/** Every addon kind, in the order the engine dresses a weapon. */
export const WEAPON_ADDON_KINDS: Array<WeaponAddonKindEntry> = [
  { bones: ["wpn_scope"], kind: "scope", label: "Scope" },
  { bones: ["wpn_silencer"], kind: "silencer", label: "Silencer" },
  { bones: ["wpn_launcher", "wpn_grenade_launcher"], kind: "grenadeLauncher", label: "Grenade launcher" },
];

/** An addon item that fits a weapon. */
export type WeaponAddon = {
  /** The item's section (`scope_name`, `silencer_name`, `grenade_launcher_name`). */
  section: string;
  /** Where its icon lies over the weapon's, from that one's top left corner, in inventory cells. */
  offset: Vector2d;
};

/** A bone of a weapon's model that an addon shows or hides, with every bone under it. */
export type WeaponAddonBone = {
  name: string;
  /** Whether it is shown while the addon is fitted: not where the addon draws as a model of its own. */
  isShownFitted: boolean;
  /** Whether it is shown without the addon, as iron sights a scope takes the place of are. */
  isShownBare: boolean;
};

/** What an addon is to a weapon, which carries at most one of each. */
export enum EWeaponAddonKind {
  SCOPE = "scope",
  SILENCER = "silencer",
  GRENADE_LAUNCHER = "grenadeLauncher",
}

/** Every `EWeaponAddonKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WeaponAddonKind = `${EWeaponAddonKind}`;

/** Addon kind table row: what every view calls a kind, and what a weapon's model hangs it from. */
export type WeaponAddonKindEntry = {
  kind: WeaponAddonKind;
  label: string;
  /** The bones the engine looks it up by; a model has one of them at most. */
  bones: Array<string>;
};

/** A weapon's place for one kind of addon. */
export type WeaponAddonSlot = {
  kind: WeaponAddonKind;
  status: WeaponAddonStatus;
  /** The items that fit, in the config's order; none but for [`WeaponAddonStatus::Attachable`]. */
  addons: Array<WeaponAddon>;
  /** The bones of the weapon's model it shows or hides, whether or not the model has them. */
  bones: Array<WeaponAddonBone>;
};

/** Whether a weapon takes an addon, `ALife::EWeaponAddonStatus`. */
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

/** The addons a weapon takes, as `CWeapon::Load` reads them. */
export type WeaponAddons = {
  /** One of every kind, in the order of [`WEAPON_ADDON_KINDS`](crate::WEAPON_ADDON_KINDS). */
  slots: Array<WeaponAddonSlot>;
};
