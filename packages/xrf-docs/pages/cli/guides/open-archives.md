# Look into archives

Games keep their files in archives with the extensions `.db`, `.db0`, `.db1` and so on, or `.xdb`. The
[`archive`](/cli/archive/) commands list, search, extract and check what is in them. None of them changes an archive.

Give each command one archive, or a directory. A directory is read as one set: all archives in it and below it together,
as the engine sees them.

## See what is inside

```powershell
xrf-cli archive info ./db
xrf-cli archive list ./db --files
```

`info` prints the number of archives and files and their sizes. `list` prints the path of every file.

To find files by a part of their path, in upper or lower case:

```powershell
xrf-cli archive find ./db --query act_cat --files --verbose
```

```txt
textures\act\act_cat.thm [174 B, 174 B stored, 174 B unpacked, raw, ./db\gamedata.db]
textures\act\act_cat_bump.dds [341 KB, 341 KB stored, 341 KB unpacked, raw, ./db\gamedata.db]
```

These are two of the files it finds. [`--verbose`](/cli/shared-options#verbose) adds the sizes and the archive each file
is in. If several files have the same contents, the archive stores them once, and the line names the others.

To see which of several files the engine uses, together with the files outside archives, see
[Find where a file comes from](/cli/guides/find-files).

## Take out a file or a directory

```powershell
xrf-cli archive extract ./db --file configs\system.ltx --dest ./system.ltx
xrf-cli archive extract ./db --directory configs --dest ./configs
```

Write the path as `list` prints it. `/` works in place of `\`, and upper or lower case does not matter. `--dest` is the
new file for `--file`, and the directory that receives the contents for `--directory`.

## Unpack everything

```powershell
xrf-cli archive unpack ./db --dest ./unpacked
```

The files of a game's archives come out in `unpacked/gamedata`, not directly in `unpacked`: an archive says where in the
game its files belong, and unpacking keeps that.

- [`--dry-run`](/cli/archive/unpack#dry-run) prints the number of files and their size, and writes nothing.
- If a file that would be written already exists, the command stops before it writes anything.
  [`--force`](/cli/archive/unpack#force) replaces such files and leaves all others alone.
- New files are put in place together at the end. If the archive is damaged or the disk is full, the files that were
  there stay as they were. Replacing files therefore needs space for both the old and the new ones.

## Check archives

```powershell
xrf-cli archive verify ./db
```

The command reads every file and compares it with its checksum, so it finds archives that were damaged by a download or
a copy. It exits with code 3 if a file is damaged, and prints only how many are. To see which, add `--verbose`, or save
a [report](/cli/guides/reports) with `--report ./damaged.json`:

```txt
Check 'archive.payloads' is failed with 1 finding(s)
  failure [archive.payload] spawns\all.spawn: Invalid error: 'spawns\all.spawn' from './db\gamedata.db' unpacked with CRC 0xe5862ce0, and its descriptor records 0x050a31ab.
```

Copy or download a damaged archive again. If you cannot, take the files that are not damaged out of it with
`archive extract`; `archive unpack` stops at the first damaged one.

`archive verify` does not look at what the files mean. For that, [check the gamedata](/cli/guides/check-gamedata), which reads
archives too.
