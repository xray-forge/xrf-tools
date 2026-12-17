# xrf-weapon

What a S.T.A.L.K.E.R. weapon's config section says of its addons: which kinds it takes, which addon items fit, where
each one's icon lies over the weapon's, and which bones of its model show them. The native game reads its weapons
through it, and [xrf-sprite](../xrf-sprite/README.md) the items of an inventory sheet, so both dress a weapon alike.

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

- A kind's status is `scope_status`, `silencer_status` or `grenade_launcher_status`: `0` none fits, `1` built in, `2`
  fits when attached. The engine requires all three of a weapon.
- What fits is read only for a kind that is attached, as the engine reads it: a silencer and a launcher by `*_name`,
  `*_x` and `*_y`, and a scope by the same keys of every section `scopes_sect` lists, or of the weapon itself without
  that list. The place is read into inventory cells, from the weapon icon's top left corner: a config counts it in
  fiftieths of a cell, whatever the pixels of the icons.
- `read` reports what it cannot read through its callback, which names the key, and goes on without it.
  `read_declared` is for a viewer: it answers none for a section declaring no status and reports nothing.
- Attached or not, a disabled addon's bones are hidden and a built-in one's shown. A launcher hangs from `wpn_launcher`,
  or `wpn_grenade_launcher` in Shadow of Chernobyl's models; a bone the model lacks is for the caller to skip.
- Which are attached is the caller's: a spawn and a save keep them in one byte, a bit of `WeaponAddonKind::get_flag` each.
- With `modular_attachments` (the extended engine's) a scope draws as a model of its own, so `wpn_scope` is always
  hidden, and an attached scope swaps `wpn_scoped_hide` for `wpn_scoped_unhide`.

Upgrades change these keys in game, and are the caller's to apply before it reads the section.

## Checks

Run `cargo test --locked -p xrf-weapon`.
