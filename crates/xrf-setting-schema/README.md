# xrf-setting-schema

Describes settings once, beside each field of the type that holds them: what each takes (a flag, a number between
bounds, a choice, a choice from what a host lists at run time, a list) and the code that checks a received value
against it. Whatever edits settings reads this description rather than restating it: the editor's page
(`RENDER_FEATURE_SCHEMA` in the bindings), the game's graphics and audio panels and its console's help.

| Item             | What it is                                                                              |
| ---------------- | --------------------------------------------------------------------------------------- |
| `SettingSchema`  | The trait (`describe`, `hold_to_bounds`, typed access by keys) and its derive           |
| `SettingNode`    | A field, or a group of nodes by serialized name                                         |
| `SettingField`   | One setting: its kind, what none means where it may be unset, whether it is a tunable   |
| `SettingKind`    | What kind of value it takes: `Flag`, `Number`, `Choice`, `Supplied` or a `List`         |
| `SettingNumber`  | A number's bounds, whether it is whole, its recommended range and waste point           |
| `SettingValue`   | A value a setting holds: a flag, a whole number, a fraction, a choice's value or a list |
| `SettingEntry`   | One setting listed: its keys and its value, none while unset                            |
| `SettingRefusal` | Why keys name no setting or a value is not one it takes                                 |
| `SettingWords`   | A value, and a setting's name, as a config file or a console writes them                |
| `SettingSection` | Settings as the flat keys of an LTX section, a value past its bounds refused            |

Every setting the description holds is also read and written as a `SettingValue` by its keys, the same serialized
names `SettingNode::find_field` takes: `list_settings` and `visit_settings` list them in declared order,
`read_setting` reads one, `write_setting` writes one as given and `set_setting` writes it, holds the settings to their
bounds and answers what it now holds. A write refused changes nothing; none unsets only an optional setting.

A `Supplied` choice names the list its values come from (`gpus`, `keys`), which only its host knows: the description
says where to look, and a write takes any word, which the host checks as it uses it.

Derive it as `#[derive(SettingSchema)]` with `use xrf_setting_schema::SettingSchema;`, the field attributes as
[xrf-setting-schema-derive](../xrf-setting-schema-derive/README.md) sets them out. The `typescript-bindings` feature
mirrors the description's types for the editor.

## Checks

Run `cargo test --locked -p xrf-setting-schema`.
