# Explore dialogs

A dialog is a tree of phrases in an XML file. Its conditions, its texts and the quests that use it are in other files,
which makes it hard to follow in an editor. The [`dialog`](/cli/dialog/) commands put them together. They change
nothing.

The examples read an unpacked `gamedata` directory. Without `--source directory`, a command looks for the installed game
around the directory and reads that. You can also name an installed game itself.

## See what an NPC can say

```powershell
xrf-cli dialog list ./gamedata --source directory --profile zat_b33_stalker_snag --language eng
```

```txt
zat_b33_stalker_snag_about_cache_dialog (configs\gameplay\dialogs_zaton.xml, 17 phrases, start of zat_b33_stalker_snag): -
zat_b33_stalker_snag_share_package_dialog (configs\gameplay\dialogs_zaton.xml, 45 phrases, actor dialog of zat_b33_stalker_snag): Here's the container.
zat_b33_stalker_snag_refuse_task (configs\gameplay\dialogs_zaton.xml, 9 phrases, actor dialog of zat_b33_stalker_snag): About that container...
actor_break_dialog (configs\gameplay\dialogs.xml, 1 phrases, actor dialog of zat_b33_stalker_snag, with info global_dialogs): Laters.
Profile 'zat_b33_stalker_snag' (zat_b33_stalker_snag) offers 4 dialogs
```

`--profile` is the profile of the NPC, as the script function `profile_name()` returns it. The list has all dialogs the
player can have with the NPC: the one the NPC starts, the ones the player can choose, and those that an info portion
adds for everyone. The command does not know what happened in a game, so it cannot say which of them are offered at a
moment.

Without `--profile`, it lists all dialogs. If a text is missing in the language, its name is shown instead, such as
`zat_b33_stalker_snag_refuse_task_0`. Without `--language`, the first language that the files have is used.

## Read one dialog

```powershell
xrf-cli dialog inspect ./gamedata --source directory --dialog zat_b33_stalker_snag_about_cache_dialog --language eng
```

Each phrase is a line with its number, its text, the phrases that can follow, and what it checks and does:

```txt
  [3] - -> 31 | has_info zat_b52_reputation_task_open
  [1] - -> 11 | dont_has_info zat_b33_safe_container; dont_has_info zat_b52_reputation_task_open
  [0] - -> 1, 2, 3 | give_info zat_b33_stalker_snag_setup
```

These are three of its 17 phrases. They are in the order of the file, but the dialog always starts at phrase `0`. A
phrase shown as `-` has no text. If several files have a dialog of this name, the first counts, as in the game. Read
another with [`--file`](/cli/dialog/inspect#file).

## Find where a quest is mentioned

Search for an info portion with `--info`, or for a script function with `--functor`. Both can be repeated:

```powershell
xrf-cli dialog find ./gamedata --source directory `
  --info zat_b3_tech_drink_first_time --functor give_toolkit_1
```

```txt
Info portion 'zat_b3_tech_drink_first_time': given 0, taken 0, checked 2
  configs\gameplay\dialogs_zaton.xml zat_b3_stalker_tech_start [1111] dont_has_info zat_b3_tech_drink_first_time
  configs\gameplay\dialogs_zaton.xml zat_b3_stalker_tech_start [1112] has_info zat_b3_tech_drink_first_time
  configs\gameplay\dialogs_zaton.xml zat_b3_stalker_tech_drink_1 [0] has_info zat_b3_tech_drink_first_time (never read: the entry phrase's own condition)
No dialog gives 'zat_b3_tech_drink_first_time'; scripts, logic and tasks may still give it
Function 'give_toolkit_1': 2 references
  configs\gameplay\dialogs_jupiter.xml jup_b217_stalker_tech_instruments [11] action dialogs_zaton.give_toolkit_1
  configs\gameplay\dialogs_zaton.xml zat_b3_stalker_tech_instruments [11] action dialogs_zaton.give_toolkit_1
```

- Each line has the file, the dialog and the phrase in brackets.
- `give_toolkit_1` finds the function in every script. `dialogs_zaton.give_toolkit_1` finds only that one.
- "Never read" marks a condition without effect. The game starts a dialog at phrase `0` and checks only the conditions
  of the dialog itself, not those of the phrase. Move such a condition to the dialog.

The search covers dialogs only. If no dialog gives an info portion, a script or the logic of an NPC still may.

## Check the files

```powershell
xrf-cli dialog info ./gamedata --source directory --strict
```

This counts dialogs, phrases and links, and finds files that do not read and elements that a dialog cannot have. Without
[`--strict`](/cli/dialog/info#strict), these are only warnings, because the engine tolerates most of them. With it, they
give exit code 3. The output has only their number; add `--verbose` to see each.

It does not check that characters, functions and texts exist. The [`dialogs`](/cli/guides/gamedata-rules#dialogs) check
of `xray-gamedata verify` does.
