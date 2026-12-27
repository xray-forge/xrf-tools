# xrf-setting-schema

Describes the settings of a type beside its fields: the values each takes and the code that checks a received value.
The editor's settings page (`RENDER_FEATURE_SCHEMA` in the bindings), the game's graphics and audio panels and its
console's help all read this description.

| Item             | Description                                                                               |
| ---------------- | ----------------------------------------------------------------------------------------- |
| `SettingSchema`  | Trait (`describe`, `hold_to_bounds`, typed access by keys) and its derive                 |
| `SettingNode`    | Field, or a group of nodes by serialized name                                             |
| `SettingField`   | One setting: its kind, explanation, meaning of none if optional, whether it is a tunable  |
| `SettingKind`    | Kind of value: `Flag`, `Number`, `Choice`, `Supplied` or `List`                           |
| `SettingChoice`  | Value a choice takes, with its explanation                                                |
| `SettingNumber`  | Bounds of a number, whether it is whole, its recommended range and waste point            |
| `SettingValue`   | Value of a setting: a flag, a whole number, a fraction, a choice's value or a list        |
| `SettingEntry`   | Listed setting: its keys and its value, none while unset                                  |
| `SettingRefusal` | Reason keys name no setting, or a setting does not take a value                           |
| `SettingWords`   | Text of a value and of a setting's name in a config file or a console                     |
| `SettingSection` | Settings as the flat keys of an LTX section, refusing a value past its bounds             |

## Read and write by key

A setting is addressed by the serialized names that `SettingNode::find_field` takes, and its value is a `SettingValue`:

- `list_settings` and `visit_settings` list every setting in declared order;
- `read_setting` reads one;
- `write_setting` writes one as given;
- `set_setting` writes one, holds the settings to their bounds and returns the value it then has.

A refused write changes nothing. None unsets only an optional setting.

A `Supplied` choice names a list that only the host knows, such as `gpus` or `keys`. A write takes any word, and the
host checks it on use.

## Derive

Add `use xrf_setting_schema::SettingSchema;` and `#[derive(SettingSchema)]`. The field attributes are in
[xrf-setting-schema-derive](../xrf-setting-schema-derive/README.md). The `typescript-bindings` feature mirrors the
description's types for the editor, whose bindings hold the explanations too.

The doc comments of a setting and of each value of a choice explain them to the user, so one without does not
compile:

```rust,compile_fail
use xrf_setting_schema::SettingSchema;

#[derive(SettingSchema)]
struct Look {
  is_sharp: bool,
}
```

## Checks

Run `cargo test --locked -p xrf-setting-schema`.
