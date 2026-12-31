# List script exports

A game calls Lua functions by name: dialogs, configs and the engine itself look for them. A mod written in TypeScript
declares such functions with `extern(...)`. [`externs export`](/cli/externs/export) lists all these declarations in one
file.

## Write the list

Name the directory with the TypeScript declarations and the file to write:

```powershell
xrf-cli externs export ./src/engine/declarations --dest ./externs.html
```

```txt
Exported 938 externs to './externs.html'.
```

If the file exists, the command stops; [`--force`](/cli/externs/export#force) replaces it. If the number is 0, the
directory has no declarations: check its path.

The ending of the file chooses the format, or [`--format`](/cli/externs/export#format) does:

| Format | Use it to                                                             |
| ------ | --------------------------------------------------------------------- |
| `html` | Read the list in a browser                                            |
| `json` | Give it to another program, or keep it in a repository to see changes |
| `xml`  | Give it to a program that reads XML                                   |

Files named `*.test.ts` and `*.spec.ts` and directories named `__test__` are left out.

## Check that the list is current

If you keep the file in a repository, `--check` compares it with the declarations and writes nothing:

```powershell
xrf-cli externs export ./src/engine/declarations --dest ./externs.json --check
```

It exits with code 3 if they differ. Line endings do not count.

## What a declaration needs

- The name must be written as text, not put together from parts, and used only once.
- The types come from the declaration of the function. A type that you leave out is listed as `unknown`.
- If the export is a value and its type cannot be found, the command stops and names the place. Write the type there, as
  in `value as Type`.
