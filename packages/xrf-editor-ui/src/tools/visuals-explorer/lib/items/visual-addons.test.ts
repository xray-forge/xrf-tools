import { describe, expect, it } from "@jest/globals";
import { VisualBone } from "@xrf/ipc/types/xrf-visual";
import { EWeaponAddonKind, EWeaponAddonStatus, WeaponAddons } from "@xrf/ipc/types/xrf-weapon";

import { mockVisualBone } from "@/core/visuals/fixtures/visual.mocks";
import { mockWeaponAddonSlot } from "@/tools/visuals-explorer/fixtures/visual-addons.mocks";

import { IVisualAddon, listVisualAddons, selectBareBones, selectFittedBones } from "./visual-addons";

/** A rifle taking a scope that swaps its sights for a mount, with a silencer built in and no launcher. */
const RIFLE: WeaponAddons = {
  slots: [
    mockWeaponAddonSlot(EWeaponAddonKind.SCOPE, {
      bones: [
        { isShownBare: false, isShownFitted: false, name: "wpn_scope" },
        { isShownBare: true, isShownFitted: false, name: "wpn_scoped_hide" },
        { isShownBare: false, isShownFitted: true, name: "wpn_scoped_unhide" },
      ],
    }),
    mockWeaponAddonSlot(EWeaponAddonKind.SILENCER, { status: EWeaponAddonStatus.PERMANENT }),
    mockWeaponAddonSlot(EWeaponAddonKind.GRENADE_LAUNCHER, { status: EWeaponAddonStatus.DISABLED }),
  ],
};

const BONES: Array<VisualBone> = ["wpn_scope", "wpn_scoped_hide", "wpn_scoped_unhide", "wpn_silencer"].map(
  (name: string) => mockVisualBone({ name })
);

describe("selectBareBones", () => {
  it("shows a weapon as it is made, with only its built in addons", () => {
    expect([...selectBareBones(RIFLE)]).toEqual(["wpn_scope", "wpn_scoped_unhide", "wpn_launcher"]);
  });
});

describe("selectFittedBones", () => {
  it("swaps what an addon takes the place of, leaving other hidden bones alone", () => {
    const bare: ReadonlySet<string> = new Set([...selectBareBones(RIFLE), "magazin"]);
    const fitted: ReadonlySet<string> = selectFittedBones(bare, RIFLE.slots[0], true);

    expect([...fitted].sort()).toEqual(["magazin", "wpn_launcher", "wpn_scope", "wpn_scoped_hide"]);
    expect(selectFittedBones(fitted, RIFLE.slots[0], false)).toEqual(bare);
  });
});

describe("listVisualAddons", () => {
  function list(hidden: ReadonlySet<string>): Array<[string, boolean]> {
    return listVisualAddons(RIFLE, BONES, hidden).map((it: IVisualAddon) => [it.label, it.isFitted]);
  }

  it("offers the attachable addons alone, fitted or not by the bones hidden", () => {
    const bare: ReadonlySet<string> = selectBareBones(RIFLE);

    expect(list(bare)).toEqual([["Scope", false]]);
    expect(list(selectFittedBones(bare, RIFLE.slots[0], true))).toEqual([["Scope", true]]);
  });

  it("offers none the model has no part for", () => {
    expect(listVisualAddons(RIFLE, [mockVisualBone({ name: "wpn_scope" })], new Set())).toEqual([]);
  });
});
