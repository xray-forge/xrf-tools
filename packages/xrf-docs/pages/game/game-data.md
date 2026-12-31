# Game data

The game program contains no levels, models or sounds. It reads them from a `gamedata` directory made for it, which holds:

- **definitions**: items, weapons, armor, creatures, effects and the rules of the world, in the game's own text format;
- **configs, levels, models, textures and sounds** in the formats of the X-Ray engine. A sound can also be a `.wav`, which
  plays in place of an `.ogg` of the same name beside it.

This page shows how to change definitions and shaders. To work with the other files, use the [CLI](/cli/) and the
[editor](/editor/).

## Change a definition

Definitions are the `.ltx` files anywhere under `gamedata\definitions`. Put your changes in a new file there, such as
`my_changes.ltx`, so that an update of the game data does not overwrite them.

A header that starts with `!` changes a definition from another file, and only the fields you write:

```ltx
![item.medkit]
weight = 0.2
```

Each kind of definition has a page with all its fields, their units and defaults, such as [`item`](/game/definitions/item)
and [`weapon`](/game/definitions/weapon). [LTX files](/start/ltx-files) explains the format.

The game reads definitions once, when it starts its first game. Quit and run it again to see a change.

## Add a definition

Each page also has a template with every field of the kind. Copy it to a file of your own, give the definition a new
name and fill in the required fields.

To try a new item, give it to yourself in the console of a [development run](/game/developer-tools). The number is your
own id, which `find actor` shows:

```text
action give_item 1257 my_item
```

## Check your changes

```powershell
xrf-game validate-configs --root C:\Games\xrf\gamedata
```

The command checks the definitions and the configs together, without starting a game. It lists every problem with its
file and line:

- a **failure** is a value that the game cannot read. A game does not start while a definition has one;
- a **warning** is a value that has no effect, such as a misspelled field.

The exit code is 3 when something failed, so a script can use the command as a check.

## Change a shader

The shaders are built into the game. A file under `gamedata\shaders\xrf` replaces the shader of the same path. To get the
built-in ones as a start, write them out:

```powershell
xrf-game export-shaders --root C:\Games\xrf\gamedata
```

Keep only the files you change, since a file you leave behind also replaces the shader of a newer version. A shader that
does not compile is skipped, the built-in one is used, and the log names the file.
