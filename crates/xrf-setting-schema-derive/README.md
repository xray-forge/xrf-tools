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
  included. An `Option` of a number is described as optional and held when set, none staying none.
- `list, min = .., max = .., most = ..`: a list of positive numbers between bounds, as the sun's cascades' widths and
  sway rates are.
- `skip`: not described, where no kind of the schema's holds the field or the settings never set it; the field's doc
  says which. Whether a preset chooses a setting is no reason: that is its consumer's to select.

A unit enum is a choice of its variants as serde writes them (a variant's `rename`, or the enum's `rename_all`). A
generic type, a tuple struct and an enum with data are refused.

## Checks

Run `cargo test --locked -p xrf-setting-schema-derive -p xrf-setting-schema`. The expansion is in
[`setting_schema.rs`](src/setting_schema.rs), its naming helpers tested there; what it describes and holds is tested in
`xrf-setting-schema`, whose types it names.
