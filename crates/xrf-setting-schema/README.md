# xrf-setting-schema

Settings described once, beside each field of the type that holds them: what each takes (a flag, a number between
bounds, a choice, a list) and the code holding a received value to it. Whatever edits settings reads the description
rather than restating it: the editor's page (`RENDER_FEATURE_SCHEMA` in the bindings), the game's graphics and audio
panels and its console's help.

| Item            | What it is                                                                                   |
| --------------- | -------------------------------------------------------------------------------------------- |
| `SettingSchema` | The trait (`describe`, `hold_to_bounds`) and its derive, re-exported under one name          |
| `SettingNode`   | A field, or a group of nodes by serialized name                                              |
| `SettingField`  | What one setting takes: `Flag`, `Number`, `Choice` or `List`                                 |
| `SettingNumber` | A number's bounds, whether it is whole or may be none, its recommended range and waste point |

Derive it as `#[derive(SettingSchema)]` with `use xrf_setting_schema::SettingSchema;`, the field attributes as
[xrf-setting-schema-derive](../xrf-setting-schema-derive/README.md) sets them out. The `typescript-bindings` feature
mirrors the description's types for the editor.

## Checks

Run `cargo test --locked -p xrf-setting-schema`.
