# Translate a game

The game reads its texts from one XML file for each language and subject, each in the old encoding of its language. The
[`translation`](/cli/translation/) commands keep all languages together in JSON files instead, and build the XML files
from them.

```json
{
  "st_medkit_name": {
    "eng": "Medkit",
    "rus": "Аптечка",
    "ukr": null
  }
}
```

A text is a string or a list of strings, which are the lines of a longer text. `null` means it is not translated yet.
The languages are `eng`, `fra`, `ger`, `ita`, `pol`, `rus`, `spa` and `ukr`.

## Import the texts

Import each language that the game has:

```powershell
xrf-cli translation parse C:\Games\Anomaly --language eng --dest ./translations
xrf-cli translation parse C:\Games\Anomaly --language rus --dest ./translations
```

The second import ends like this:

```txt
Read 136 file(s), 25135 entries as 'rus' in 1.1 s
Sources: 0 created, 136 updated, 0 unchanged, 4 skipped
Entries: 25133 inserted, 0 filled, 0 unchanged, 1167 placeholder(s) added
```

The texts are read from `configs/text/<language>`, in the game's archives too. Read them from another place with
[`--prefix`](/cli/translation/parse#prefix). If the path has no `configs/text`, the command reads all of its XML files,
so you can also name a directory with nothing but the texts of one language.

- The second import adds its language to the same files. A placeholder is a `null` for a text that this language does
  not have.
- If a text is already there and differs, it is kept, and the command says how many differed.
  [`--force`](/cli/translation/parse#force) replaces it.
- A file that does not read is skipped. Add `--verbose` to see which ones and why.
- [`--dry-run`](/cli/translation/parse#dry-run) shows what an import would do.

## Add a language

[`translation initialize`](/cli/translation/initialize) adds the missing languages to every text as `null`, so that
translators see what is left:

```powershell
xrf-cli translation initialize ./translations
```

This changes the files in place and adds all eight languages.

## Check the texts

```powershell
xrf-cli translation verify ./translations --language ukr
```

```txt
Translation key missing: st_medkit_name ukr in st_items.json
Verified translation files in 0 ms, 4 checked, 2 missing, 0 the game would refuse or mangle
```

A missing text is only a warning, because the game shows its name instead. Add
[`--strict`](/cli/translation/verify#strict) to require all of them. These problems always fail the check, with exit
code 3. Add `--verbose` to see the files and texts of the last two:

| Rule                                  | Found when                                                                               |
| ------------------------------------- | ---------------------------------------------------------------------------------------- |
| `translations.unencodable`            | A text has a character that the encoding of its language does not                        |
| `translations.overlong`               | A line is longer than the engine can read, about 4,000 bytes                             |
| `translations.duplicate-across-files` | Two files have a text of the same name, so it depends on chance which one the game shows |
| `translations.collision`              | Two files of the same name in different directories would become one file                |

## Build the files for the game

Name each language that you have translated:

```powershell
xrf-cli translation build ./translations --dest ./gamedata/configs/text --language ukr --force
```

This writes `configs/text/ukr/<file>.xml` for each JSON file. [`--force`](/cli/translation/build#force) replaces files of
the same name; without it, the command stops if there is one. Without `--language`, it writes all eight languages, also
those without a single text. `--dest` must be outside the directory with the JSON files.

- A text that is not translated is written as its name.
- Directories inside `translations` are for your own order. The game looks for all files directly in the directory of
  the language, so the build puts them there.
- The build stops at a text that the game could not show or read, and names it. Nothing is written then.
- Two files with a text of the same name do not stop the build. Check the texts first to find them.

The fonts of the game decide the encoding: `eng`, `rus` and `ukr` are written as Windows-1251, `pol` as Windows-1250 and
the others as Windows-1252.

## Keep the files tidy

[`translation format`](/cli/translation/format) sorts names and languages, so changes are easy to compare. It does not
change texts:

```powershell
xrf-cli translation format ./translations
xrf-cli translation format ./translations --check
```

With `--check`, it writes nothing and exits with code 3 if a file is not formatted.
