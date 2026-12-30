# Check gamedata

[`xray-gamedata verify`](/cli/xray-gamedata/verify) reads the files of a game or a mod and lists what is wrong with
them, such as a config that names a missing texture. Run it after you build or import files, and before you publish
them.

It checks the files, not the game: a level that loads can still play badly.

## Run the check

```powershell
xrf-cli xray-gamedata verify ./gamedata
```

The path is a `gamedata` directory or the directory of an installed game, whose archives are read too. Either must
contain `configs/system.ltx`.

The last line says whether the check passed, and so does the [exit code](/cli/#exit-codes): 0 when it passed, 3 when it
found problems.

The original games have problems of their own. Save a report of the game before you change it, to see later which
problems are yours:

```powershell
xrf-cli xray-gamedata verify ./gamedata --report ./before.json
```

## Run only some checks

Every check runs by default. After a change to scripts and configs, two are enough:

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks scripts,ltx
```

[Checks and rules](/cli/guides/gamedata-rules) lists the checks. A misspelled name prints the list too.

## Read the findings

Add [`--verbose`](/cli/shared-options#verbose) to see the severity and the rule of each finding:

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks textures --verbose
```

```txt
Check 'textures' is failed with 8 finding(s)
  warning [textures.bump-declaration] textures/briks/briks_collector_ceiling.thm: Texture descriptor asks for a bump in mode 'Parallax' with an empty name
  failure [textures.bump] textures/wall/wall_stucco_07.thm: Texture descriptor declares bump 'wall\wall_stucco_07_bump' that is not in gamedata, the engine binds 'ed\ed_dummy_bump'
```

- A **failure** is a mistake to correct. One is enough to fail the check. Not every failure stops the game: a config that
  is not formatted is one too.
- A **warning** is something the engine tolerates and that may be intended. The check passes with warnings.
- The name in brackets is the rule. [Checks and rules](/cli/guides/gamedata-rules) says what each one means.

[`--strict`](/cli/xray-gamedata/verify#strict) makes warnings fail the check, and decodes every sound completely, which
takes longer.

## Check a game with patched configs

Anomaly and mods for it change configs with patch files, `mod_<name>_*.ltx`. Without `--dltx`, the check reads the
configs as if the patches did not exist:

```powershell
xrf-cli xray-gamedata verify C:\Games\Anomaly --dltx
```

Anomaly's engine also reads some values differently from Call of Pripyat and OpenXRay. The command recognizes it by the
engine's programs or by files that only Anomaly has, and prints its choice in the line that starts with `Engine:`. If it
is wrong, for example for a `gamedata` directory on its own, name the engine:

```powershell
xrf-cli xray-gamedata verify ./gamedata --dltx --engine extended
```

## Leave files out

By default, the check skips files that belong to a repository or an editor and not to the game, such as `.git` and
`README.md`. [`--ignore`](/cli/xray-gamedata/verify#ignore) **replaces** that list, so repeat the entries you still
need:

```powershell
xrf-cli xray-gamedata verify ./gamedata --ignore .git --ignore README.md --ignore docs
```

## Read the report in a script

`--report <PATH>` writes a file that holds all findings, and [`--json`](/cli/shared-options#json) prints the same to
standard output. Use the exit code to tell whether the check passed, and `result.checks` for the details:

| Field      | Contents                                               |
| ---------- | ------------------------------------------------------ |
| `id`       | Name of the check, such as `textures`                  |
| `status`   | `passed`, `failed`, `error`, `incomplete` or `skipped` |
| `summary`  | Its result in one line                                 |
| `duration` | Time in milliseconds, or `null` if it did not run      |
| `findings` | List of findings                                       |

A finding looks like this:

```json
{
  "message": "Mesh references missing motion 'dynamics\\devices\\dev_bolt\\dev_bolt_hud_animation'",
  "ruleId": "meshes.motion-validation",
  "severity": "failure",
  "subject": "meshes/ogf/dev_bolt_hud.ogf"
}
```

Compare findings by `ruleId` and `subject`. The text of `message` can change between versions. `subject` is `null` when
the finding concerns no single file.

`result.skippedMounts` lists archives that could not be opened. Their files were not checked.

## If it is slow

The check uses every processor core. Lower [`--jobs`](/cli/xray-gamedata/verify#jobs) to keep the computer usable, not
to make it faster; the findings stay the same.

`--trace-reads` adds `result.reads` to the report, with the number of files and bytes read and the files read most
often.
