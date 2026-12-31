# xrf-cli-sound

The `sound` commands of `xrf-cli`, for sounds whose settings are in definition files.

| Command       | Purpose                                                                 |
| ------------- | ----------------------------------------------------------------------- |
| `import-xray` | Copies X-Ray sounds, and writes how far and how loud they play as rules |
| `verify`      | Checks sounds and their definitions against each other                  |

## Import from X-Ray

`import-xray` takes a game data tree or its `sounds` directory, and writes a tree of its own:

- every `.ogg` and `.wav` under `sounds/`, byte for byte, with its path in lower case;
- the rules of their settings under `definitions/sounds/`, a file for each directory right under `sounds`.

With `--definitions-only` it writes the rules alone, for sounds that stay where they are. The destination may then be
the tree itself. `xrf-game import-xray-definitions` writes the same rules for the `.ogg` files of a tree among the
game's other definitions.

A game's `.ogg` has its settings in its comment, which stays in the copy. A `.wav` of the SDK has them in the `.thm`
beside it, which is not copied.

- **Every setting is kept as it was.** The rules are read again and each sound is looked up, and the import fails with
  nothing written when one has another value.
- **All sounds are imported at once.** A part of a tree is refused, since its rules would replace those of the whole.
- The type for the AI and the quality of a `.thm` are not kept. `--json` and `--report` list them for each sound.
- A sound without a comment or a `.thm` has the defaults, and a warning names it.
- An `.ogg` or a `.thm` that does not read is an error and its sound is left out, and so is the second of two files for
  one sound, such as `shot.ogg` and `shot.wav`. The others are written. A `.wav` itself is copied without a check.
- **Rules already at the destination are in the way**, since they would count beside the new ones. `--force` removes
  every `.ltx` with a rule or a preset under `definitions/sounds/` there, those written by hand too, and replaces the
  sounds. A file of `sound` definitions alone stays, unless the rules go to its path.
- What stays must read beside the new rules. Where it does not, as with a file that does not parse or a preset that
  would go, nothing is written, and the error names each failure.
- A sound at the destination that the import does not write stays, and a warning names it.

[xrf-sound-xray-import](../../../../crates/xrf-sound-xray-import/README.md) reads the settings and makes the rules. This
crate owns the arguments, the sweep, what it writes and the report.

## Verify sounds

`verify` takes a game data tree, decodes every sound in it and compares the files with the definitions under
`definitions/sounds/`. It changes nothing.

A mod is checked with the game under it: `xrf-cli sound verify ./mod --root ./gamedata`. The definitions of both are
read together, as the game does. The game is checked alone too, and the faults that it has without the mod are left
out. A line of the game that the mod breaks is reported, as when both declare one rule. Without `--root` every sound
that the mod takes from the game would be missing. A root may be an installation with archives, and one that does not
open is an error.

A failure keeps the game from playing a sound, or from playing all of it. The exit code is then 3:

| Rule                 | What is wrong                                                                            |
| -------------------- | ---------------------------------------------------------------------------------------- |
| `sound.unreadable`   | A file does not decode, is empty, has over two channels, or is a WAV or a FLAC cut short |
| `sound.missing-file` | A `sound` names a file that no root has                                                  |
| `sound.definition`   | A definition does not follow its schema. The lesser of these are warnings                |

A warning is a likely mistake:

| Rule                          | What is wrong                                                                        |
| ----------------------------- | ------------------------------------------------------------------------------------ |
| `sound.duplicate`             | Two files of the tree are one sound, as `shot.wav` and `shot.ogg` are: the WAV plays |
| `sound.unused-rule`           | A rule's directory has no sound, or a name in its `files` fits none                  |
| `sound.rule-tie`              | Two rules fit a sound equally well and set it differently: the first by name wins    |
| `sound.unchecked-definitions` | Definitions have errors, also those of a root, so none was compared with files       |

Files of two roots are no duplicates, since a mod replaces a sound that way. Rules that set different settings, or the
same value, are no tie.

## Checks

Run `cargo test --locked -p xrf-cli-sound` from the repository root.
