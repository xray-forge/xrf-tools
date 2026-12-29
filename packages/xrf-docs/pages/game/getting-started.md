# Getting started

You need:

- the game program, [extracted](/start/installation#extract-the-archives) to a directory of its own;
- the [game data](/game/game-data) made for it, a directory named `gamedata`.

::: warning The game data is not published yet
Until then, the game program has nothing to run. The files of the original games do not work with it as they are.
:::

The examples start `xrf-game` by name, which needs its directory [in `PATH`](/start/installation#run-from-any-directory).
Replace `C:\Games\xrf\gamedata` with the path of your `gamedata` directory.

## Start a game

Open the main menu and select **Start**:

```powershell
xrf-game --root C:\Games\xrf\gamedata
```

Or go straight into a new game. `all` is the name of the spawn file, which places every object of the world:

```powershell
xrf-game start all --root C:\Games\xrf\gamedata
```

The first start of a level takes longer than later ones, which reuse data that the game keeps in
[its cache](/game/files#where-files-are-kept).

## Look around

Move with W, A, S and D, look with the mouse, and take items with F. Escape opens the menu and pauses the game.
[Controls](/game/controls) lists the other keys.

## If the game does not start

The menu shows the reason when a game cannot be opened, and so does the [log](/game/files#logs-and-reports). Two checks
cover the usual causes:

- `--root` must be the `gamedata` directory itself, not the directory that contains it.
- [`xrf-game validate-configs`](/game/command-line/validate-configs) lists mistakes in the game data with their file and
  line, which helps after you changed it:

  ```powershell
  xrf-game validate-configs --root C:\Games\xrf\gamedata
  ```
