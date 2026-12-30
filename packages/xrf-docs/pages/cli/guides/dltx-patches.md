# Configs with DLTX patches

DLTX is a feature of Anomaly's engine and engines made from it. It lets a mod change a config without editing it: the
mod adds a file named after the config, `mod_<name>_*.ltx`, with only the changes. For example, `mod_system_my_mod.ltx`
beside `system.ltx` patches it.

## Read patched configs

Other X-Ray games have no such patches, so commands do not apply them by default. Add `--dltx` for a game that has them:

```powershell
xrf-cli ltx verify C:\Games\Anomaly --dltx
xrf-cli xray-gamedata verify C:\Games\Anomaly --dltx
```

All commands that read `system.ltx` or other configs have the option.

::: tip Use it even when there are no patches

DLTX also changes how ordinary configs are read, as [the table below](#what-dltx-changes) shows. The result for Anomaly
is wrong without the option.

:::

To see which patch a value comes from, [inspect the section](/cli/guides/inspect-configs#see-what-the-game-uses).

## Write a patch

Put the patch in the same directory as the config. It must be named after a config that the game opens itself, such as
`system.ltx`, and can change every section in the files which that config includes. A patch named after an included
file, such as `mod_w_ak74_my_mod.ltx`, has no effect.

| In a patch          | Effect                                                |
| ------------------- | ----------------------------------------------------- |
| `![section]`        | Changes a section that exists                         |
| `@[section]`        | Changes a section, or adds it if it does not exist    |
| `!![section]`       | Deletes a section. Those that inherit from it stay    |
| `![section]:parent` | Adds a parent to inherit from. `:!parent` removes one |
| `field = value`     | Sets a field                                          |
| `!field`            | Deletes a field                                       |
| `>field = a, b`     | Adds values to a list                                 |
| `<field = a, b`     | Removes values from a list                            |

A patch always wins over the config it patches. If several patches set the same field, the one whose file name comes
last in the alphabet wins.

## What DLTX changes

|                               | Without DLTX                                       | With DLTX                                                             |
| ----------------------------- | -------------------------------------------------- | --------------------------------------------------------------------- |
| Order of sections             | A parent must come before the section that uses it | Any                                                                   |
| A parent that does not exist  | The game stops                                     | The parent is ignored. The game says nothing, but these commands warn |
| Two sections of the same name | The game stops                                     | The game stops, unless one is marked as a change with `![section]`    |
