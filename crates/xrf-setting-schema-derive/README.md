# xrf-setting-schema-derive

The `SettingSchema` derive that [xrf-setting-schema](../xrf-setting-schema/README.md) re-exports. Depend on
`xrf-setting-schema` and name it `xrf_setting_schema::SettingSchema`; the expansion refers to `::xrf_setting_schema` and
does not compile without it.

## `SettingSchema`

A struct describes each field under its serialized name (as written, or under `rename_all = "camelCase"` or a field's
`rename`), according to its `#[setting(..)]`, and holds each to that description in `hold_to_bounds`:

- None: what its type describes, a `bool` a flag, another setting type its group or choice.
- `min = .., max = ..`, optionally `integer`, `recommended = [.., ..]` and `wasted_above = ..`: a number between
  bounds, whole where `integer` says so or its type is; each value any expression that casts to `f32`, a constant
  included.
- `list, min = .., max = ..`: a list of numbers between bounds. A `Vec` is given the `most = ..` it holds, and
  `least = ..` where it holds a few at the least (none unless given), as the sun's cascades' widths and sway rates are;
  an array holds its length and is given neither, as a colour's channels are.
- `supplied = ..`: a choice of the values a host lists at run time under the name given, any expression that makes a
  `&str` (`RenderGpu::LIST`), as the machine's GPUs or the key names are; it takes no bounds, and its type converts
  through its own `SettingScalar` (a `String`, or a word its type writes by hand).
- `skip`, alone: no setting at all, a field the settings never set, such as one a run measures; the field's doc says
  which. Whether a preset chooses a setting is no reason: that is its consumer's to select.

Beside any but `skip`:

- `none = ".."`: what none means for an `Option` field (`"no limit"`), which is described as its inner type may be
  unset, and held when set, none staying none. Every `Option` names one, and a field that is not one is refused one.
- `tuning`: a tunable, which the level's look, the weather or development chooses: described and held like any
  setting, but left out of a player's menu. On a group, every field of it.

A unit enum is a choice of its variants as serde writes them (a variant's `rename`, or the enum's `rename_all`). A
generic type, a tuple struct and an enum with data are refused.

Each described field is also read and written by its serialized name. One value converts through its type's
`SettingScalar`: a number or a list (`f32`, `u32`, `Vec<f32>`, an `[f32; N]`), a flag, a choice, a word (`String`), or
an `Option` of
one, unset by none; a group is reached through its own `SettingSchema` and is never optional. A unit enum gets its
`SettingScalar` too, its variants by the names it describes. A skipped field is no setting to either.

## Checks

Run `cargo test --locked -p xrf-setting-schema-derive -p xrf-setting-schema`. The expansion is in
[`setting_schema.rs`](src/setting_schema.rs), its naming helpers and refusals tested there; what it describes and holds
is tested in `xrf-setting-schema`, whose types it names.
