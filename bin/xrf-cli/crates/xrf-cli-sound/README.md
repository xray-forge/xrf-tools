# xrf-cli-sound

The `sound` commands of `xrf-cli`, for sounds whose settings are in definition files.

| Command       | Purpose                                                                 |
| ------------- | ----------------------------------------------------------------------- |
| `import-xray` | Copies X-Ray sounds, and writes how far and how loud they play as rules |

## Import from X-Ray

`import-xray` takes a game data tree or its `sounds` directory, and writes a tree of its own:

- every `.ogg` and `.wav` under `sounds/`, byte for byte, with its path in lower case;
- the rules of their settings under `definitions/sounds/`, a file for each directory right under `sounds`.

With `--definitions-only` it writes the rules alone, for sounds that stay where they are. The destination may then be the
tree itself. `xrf-game import-xray-definitions` writes the same rules for the `.ogg` files of a tree among the game's other definitions.

A game's `.ogg` has its settings in its comment, which stays in the copy. A `.wav` of the SDK has them in the `.thm`
beside it, which is not copied.

- **Every setting is kept as it was.** The rules are read again and each sound is looked up, and the import fails with
  nothing written when one has another value.
- **All sounds are imported at once.** A part of a tree is refused, since its rules would replace those of the whole.
- The type for the AI and the quality of a `.thm` are not kept. `--json` and `--report` list them for each sound.
- A sound without a comment or a `.thm` has the defaults, and a warning names it.
- An `.ogg` or a `.thm` that does not read is an error and its sound is left out, and so is the second of two files for
  one sound, such as `shot.ogg` and `shot.wav`. The others are written. A `.wav` itself is copied without a check.
- **Rules already at the destination are in the way**, since they would count beside the new ones. `--force` removes every
  `.ltx` with a rule or a preset under `definitions/sounds/` there, those written by hand too, and replaces the sounds. A
  file of `sound` definitions alone stays, unless the rules go to its path.
- What stays must read beside the new rules. Where it does not, as with a file that does not parse or a preset that would
  go, nothing is written, and the error names each failure.
- A sound at the destination that the import does not write stays, and a warning names it. The `.ltx` beside a sound
  stays too, and still overrules the rules.

[xrf-sound-xray-import](../../../../crates/xrf-sound-xray-import/README.md) reads the settings and makes the rules. This
crate owns the arguments, the sweep, what it writes and the report.

## Checks

Run `cargo test --locked -p xrf-cli-sound` from the repository root.
