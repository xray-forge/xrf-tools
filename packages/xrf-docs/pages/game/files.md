# Saves and files

## Save and load

Press F5 for a quick save and F9 to load the newest save. The **Saves** window in the menu lists all saves. There you
can save under a name, load a save or delete it.

The console commands [`save`](/game/console/general#save) and [`load`](/game/console/general#load) take a name too:

```text
save Before the bridge
load Before the bridge
```

- Quick saves use three names in turn, so a new one replaces the oldest of the three.
- Saving under an existing name replaces that save. The previous version stays beside it as a backup, which the game
  loads if the save is damaged.
- A save from another version of the game, or from changed game files, still loads. The log lists what differs, and items
  that no longer exist are left out.

Saves of the original games do not load.

To open a save without the menu, give its file:

```powershell
xrf-game load C:\Tools\xrf\appdata\saves\before_the_bridge.xrfgs --root C:\Games\xrf\gamedata
```

## Where files are kept

The game writes to `appdata` beside `xrf-game.exe`. If that directory cannot be written, it uses
`%LOCALAPPDATA%\com.xrf.game` instead.

| Path           | Contents                                                            |
| -------------- | ------------------------------------------------------------------- |
| `saves\`       | Saves, `.xrfgs`, and their backups, `.xrfgs.bak`                    |
| `settings.ltx` | [Settings](#settings-file) that you changed                         |
| `screenshots\` | Screenshots, `.png`                                                 |
| `logs\`        | A log for each run                                                  |
| `crashes\`     | [Reports](#logs-and-reports) of crashes, freezes and lost GPUs      |
| `cache\game\`  | Data prepared from the game files, which can be deleted at any time |

Playing never changes the [game data](/game/game-data).

## Settings file

Change settings in the [console](/game/console/) or in `settings.ltx`. The file names a preset, `high` or `ultra`, and
holds only the values that differ from it:

```ltx
[settings]
preset = ultra

[render.frame_rate]
limit = 120

[audio.volumes]
music = 0.5
```

The section is the path of a [setting](/game/settings/) without its last part, and the key is that last part. The game
reads the file when it starts. When it quits, it writes the settings you changed in the console and keeps your comments.

To try a value for one run without saving it, use [`--set`](/game/command-line/shared-options#set):

```powershell
xrf-game --root C:\Games\xrf\gamedata --set render.frame_rate.limit=60
```

## Logs and reports

Each run writes a log to `logs\`. Look there first when something does not work: problems with the game data are listed
as warnings and errors. [`RUST_LOG`](/game/environment-variables#RUST_LOG) sets how much is logged.

After a crash, a message names the directory of the report. A freeze or a lost GPU leaves a report without a message.
Attach the whole directory when you [report a problem](https://github.com/xray-forge/xrf-tools/issues).

::: info Reports describe your computer
A report holds a copy of the log and the settings, the names of the processor and the GPU, and paths of your files.
Read it before you share it.
:::
