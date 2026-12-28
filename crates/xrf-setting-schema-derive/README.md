# xrf-setting-schema-derive

The `SettingSchema` derive that [xrf-setting-schema](../xrf-setting-schema/README.md) re-exports. Depend on
`xrf-setting-schema` and name it `xrf_setting_schema::SettingSchema`; the expansion refers to `::xrf_setting_schema` and
does not compile without it.

## `SettingSchema`

A struct describes each field under its serialized name (as written, or under `rename_all = "camelCase"` or a field's
`rename`), and `hold_to_bounds` holds each field to that description. `#[setting(..)]` gives the kind:

- No attribute: the kind of the field's type. A `bool` is a flag, and another setting type is its group or choice.
- `min = .., max = ..`: a number between bounds, whole where its type is or with `integer`. It also takes
  `recommended = [.., ..]` and `wasted_above = ..`. Each value is any expression that casts to `f32`, such as a
  constant.
- `list, min = .., max = ..`: a list of numbers between bounds, such as the sun's cascade widths. A `Vec` also needs
  `most = ..`, its greatest length, and may take `least = ..`, its smallest (zero by default). An array, such as a
  colour, has a fixed length and takes neither.
- `supplied = ..`: a choice of the values a host lists at run time, such as the machine's GPUs. The name of the list is
  any expression giving a `&str` (`RenderGpu::LIST`). It takes no bounds, and the field's type converts through its own
  `SettingScalar` (a `String`, or a handwritten one).
- `skip`, alone: not a setting, such as a field a run measures. The field's doc gives the reason.

These go beside any of them but `skip`:

- `none = ".."`: the meaning of none for an `Option` field, such as `"no limit"`. Every `Option` needs it, and another
  field may not have it. The field is described as its inner type that may be unset, and is held to its bounds when set.
- `tuning`: a tunable, chosen by the level's look, the weather or development. It is described and held like any
  setting, but left out of a player's menu. On a group it covers every field.

A unit enum is a choice of its variants as serde writes them (a variant's `rename`, or the enum's `rename_all`). A
generic type, a tuple struct and an enum with data are refused.

A setting's doc comment is its explanation (`SettingField::about`), its lines joined into one, so write it for a player
or a modder. The doc comment of a choice's variant explains that value the same way (`SettingChoice::about`). A setting
or a variant without one does not compile. A group needs none, and its doc comment is not kept.

Each described field is also read and written by its serialized name. A single value converts through its type's
`SettingScalar`: a number or a list (`f32`, `u32`, `Vec<f32>`, `[f32; N]`), a flag, a choice, a word (`String`), or an
`Option` of one. A unit enum gets its `SettingScalar` from the derive. A group is reached through its own
`SettingSchema` and is never optional.

## Checks

Run `cargo test --locked -p xrf-setting-schema-derive -p xrf-setting-schema`. The expansion and its refusals are in
[`setting_schema.rs`](src/setting_schema.rs); the described settings are tested in `xrf-setting-schema`.
