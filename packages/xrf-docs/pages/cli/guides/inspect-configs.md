# Find a value in the configs

The settings of a game are spread over hundreds of
[`.ltx` files](/start/ltx-files#differences-from-x-ray-configs) that include each other, and one section can inherit
from others. These commands tell where a value is written and which value the game ends up with.

They read a directory of configs or an installed game, including the configs in its archives. For Anomaly, add
[`--dltx`](/cli/guides/dltx-patches) to each of them.

## See what the game uses

[`ltx inspect`](/cli/ltx/inspect) shows a section as the game reads it, with the file each value comes from:

```powershell
xrf-cli ltx inspect ./gamedata/configs --dltx --section wpn_ak74
```

```txt
[wpn_ak74] resolved from system.ltx (dltx)
  declared in items\w_ak74.ltx
  inherits wpn_base
  $schema    = $wpn_patched          set by w_ak74.ltx (depth 1)
  ammo_class = ammo_a,ammo_b,ammo_c  set by mod_system_aaa.ltx ('>', depth -200)
  cost       = 9000                  set by mod_system_xxx.ltx (depth -400)
4 field(s), 0 diagnostic(s)
```

In this example, two patches change the weapon, and its cost is the one from `mod_system_xxx.ltx`.

The game starts reading from several files, such as `system.ltx`. If more than one of them leads to a section of this
name, the command shows the first in alphabetical order, which is often not the one you want, and names the others:

```txt
2 entry points declare '[wpn_ak74]'; showing the first. Others: system.ltx
[wpn_ak74] resolved from plugins\actor_effects.ltx (dltx)
```

Weapons, items and characters come from `system.ltx`. Choose it with `--entry`:

```powershell
xrf-cli ltx inspect ./gamedata/configs --dltx --section wpn_ak74 --entry system.ltx
xrf-cli ltx inspect C:\Games\Anomaly --dltx --section wpn_ak74 --entry configs\system.ltx
```

The name starts from the directory you give the command, so it has `configs\` for an installed game.

## Find every place it is written

[`ltx find`](/cli/ltx/find) searches all configs, also those that the game never reads:

```powershell
xrf-cli ltx find ./gamedata/configs --section wpn_ak74
xrf-cli ltx find ./gamedata/configs --field ammo_class --value 5.45
```

```txt
weapons\w_ak74.ltx:53 [wpn_ak74] ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap - declaration
weapons\w_ak74u.ltx:48 [wpn_ak74u] ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap - declaration
Found 8 statement(s) in 6 config(s): 8 declaration(s), 0 patch(es)
```

Each line has the file and line to open. `[archived]` marks a file in an archive, which you cannot edit there.

- `--section` and `--field` must be the whole name, without brackets or signs such as `!`. Upper and lower case count
  for fields, but not for sections, as in the game.
- `--value` finds every value that contains the text, in the same case.
- With `--section` alone, the result is the headers of the section. Add `--field` or `--value` to get lines with values.

If nothing matches, the command still exits with code 0. Code 1 means that a config could not be read, so the search may
have missed something; the output names it.

## List the files

[`ltx list`](/cli/ltx/list) prints every config with the file that includes it. A file that no other includes is an
entry point: the game or a script opens it by its name.

```powershell
xrf-cli ltx list ./gamedata/configs
```

```txt
zones\zone_teleport.ltx - included by zones\zones.ltx
zones\zones.ltx - included by system.ltx
1944 configs: 1702 entry points, 242 included, 0 schemas, 0 attachments, 0 archived
```
