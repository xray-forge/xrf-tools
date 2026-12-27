# xrf-weapon

Reads a weapon's addons from its config section: which kinds it takes, which addon items fit, where each addon icon sits
over the weapon icon, and which model bones show them. [xrf-sprite](../xrf-sprite/README.md) reads weapons through it.
The native game makes the same `WeaponAddons` from its own definitions, so both dress a weapon the same way.

```rust
use xrf_ltx::Ltx;
use xrf_weapon::{WeaponAddonKind, WeaponAddons, WeaponBoneVisibility};

let ltx: Ltx = Ltx::read_from_str(
  "[wpn_pm]\nscope_status = 0\nsilencer_status = 2\ngrenade_launcher_status = 0\n\
   silencer_name = wpn_addon_silencer\nsilencer_x = 90\nsilencer_y = 4\n",
)
.unwrap();
let addons: WeaponAddons = WeaponAddons::read(&ltx, "wpn_pm", &mut |key, problem| panic!("{key} {problem}"));
let bones: Vec<WeaponBoneVisibility> = addons.list_bones(|kind| kind == WeaponAddonKind::Silencer);

assert!(bones.iter().any(|it| it.bone == "wpn_silencer" && it.is_visible));
assert!(bones.iter().any(|it| it.bone == "wpn_scope" && !it.is_visible));
```

## Status

Each kind has a status key: `scope_status`, `silencer_status` or `grenade_launcher_status`. The engine requires all
three.

| Value | `WeaponAddonStatus` | Meaning            |
| ----- | ------------------- | ------------------ |
| `0`   | `Disabled`          | Nothing fits       |
| `1`   | `Permanent`         | Built in           |
| `2`   | `Attachable`        | Fits when attached |

## Fitting addons

Fitting items are read only for an `Attachable` kind, as the engine reads them:

- A silencer or grenade launcher uses `*_name`, `*_x` and `*_y` of the weapon.
- A scope uses the same keys in every section `scopes_sect` lists, or in the weapon itself when there is no list.

The icon offset is in inventory cells from the weapon icon's top-left corner. Configs write it in fiftieths of a cell,
whatever the icon pixel size.

`WeaponAddons::read` (or `read_with`, for sections that are not an `Ltx`'s own) reports each unreadable key through its
callback and continues without it; an unreadable status reads as `Disabled`. `WeaponAddons::read_declared` is for
viewers: it returns `None` for a section with no status key and reports nothing.

## Bones

`WeaponAddons::list_bones` returns bone visibility in the order the engine sets it:

- A disabled addon's bones are hidden and a built-in addon's are shown, whatever the attached flags say.
- A grenade launcher hangs from `wpn_launcher`, or `wpn_grenade_launcher` in Shadow of Chernobyl models. The caller
  skips bones the model lacks.
- With `modular_attachments`, a scope draws as its own model, so `wpn_scope` is always hidden. An attached scope hides
  `wpn_scoped_hide` and shows `wpn_scoped_unhide`; without a scope it does the reverse.

The caller decides which addons are attached. Spawns and saves keep them in one byte, one bit per kind
(`WeaponAddonKind::get_flag`). Upgrades change these keys in game, so the caller applies them before reading the
section.

## Checks

Run `cargo test --locked -p xrf-weapon`; `cargo bench -p xrf-weapon --bench addons` times reading addons and listing
their bones.
