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

[Command line](/game/command-line/) lists every command with its options.

## Game files

`--root` is the directory with the game files: an installed game with its archives, or a directory with an unpacked
`gamedata`. Without it, the game uses its own directory.

## Configuration

- [Settings](/game/settings/) change the picture, the sound, the controls and the window.
- [Console](/game/console/) commands act on a running game, or on a game without a window.
- [Definitions](/game/definitions/) are the files that describe items, weapons, creatures and rules.
- [Script functions](/game/script-functions) are what those files and scripts can call.

A tool can control a running game over the bridge and [read its state](/game/bridge-reads).
