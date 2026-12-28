# Game

`xrf-game` is a new engine that runs X-Ray games from their original files. It opens a level in a window and lets you
walk around in it.

::: warning In development
The game is an early prototype. Many features of Call of Pripyat are missing, and commands and options can change.
:::

## Usage

The examples start `xrf-game` by name, which needs its directory
[in `PATH`](/start/installation#run-from-any-directory). Replace `C:\Games\stalker` with the directory of your game.

Open the main menu:

```powershell
xrf-game --root C:\Games\stalker
```

Start a new game without the menu. `all` is the name of the spawn file to start from:

```powershell
xrf-game start all --root C:\Games\stalker
```

List all commands and options:

```powershell
xrf-game help
```

## Game files

`--root` is the directory with the game files: an installed game with its archives, or a directory with an unpacked
`gamedata`. Without it, the game uses its own directory.
