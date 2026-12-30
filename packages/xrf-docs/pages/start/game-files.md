# Game files

The CLI and the editor work with the files of S.T.A.L.K.E.R. games: an installed game, or a copy of its files that you
unpacked. This page explains the difference and shows how to make such a copy.

## Installed and unpacked games

An installed game keeps most of its files in archives, such as `configs.db`. A file named `fsgame.ltx` in its directory
tells the engine where the archives and the other files are.

`gamedata` is a directory with the same files unpacked, in directories by kind:

| Directory  | Contents                                                                  |
| ---------- | ------------------------------------------------------------------------- |
| `configs`  | Text files, [`.ltx`](/start/ltx-files) and `.xml`, that describe the game |
| `levels`   | Levels                                                                    |
| `meshes`   | Models and their animations                                               |
| `scripts`  | Lua scripts                                                               |
| `sounds`   | Sounds, `.ogg`                                                            |
| `spawns`   | Where the objects of the world are placed at the start                    |
| `textures` | Textures, `.dds`, and their descriptors, `.thm`                           |

An installed game can have a `gamedata` directory too. The engine takes a file from there before one of the same path in
an archive, which is how most mods change a game.

## Unpack a game

This needs the [CLI](/start/installation) and several gigabytes of free space. Give it the directory with the game's
archives and a directory for the files:

```powershell
xrf-cli archive unpack C:\Games\stalker --dest C:\Work
```

The files come out in `C:\Work\gamedata`. The archives are only read. Add [`--dry-run`](/cli/archive/unpack#dry-run) to
see what would be written without writing it.

## Check the files

```powershell
xrf-cli xray-gamedata verify C:\Work\gamedata
```

The command reads the files and lists the problems it finds, such as a config that refers to a missing texture. The
original game has some too, so save the first result to compare with later ones.

## Next steps

- [Editor](/editor/): browse the files.
- [CLI](/cli/): convert, change and pack them.

The [game](/game/) does not run with these files. It needs [game data made for it](/game/game-data).
