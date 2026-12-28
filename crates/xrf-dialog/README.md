# xrf-dialog

Reads S.T.A.L.K.E.R. dialog XML into conversations, phrases, links and script elements, with source ranges and parse
issues. It feeds the editor's dialog viewer and `xrf-cli dialog`.

Dialogs live in `dialog*.xml` under `configs\gameplay`. Each `dialog` holds phrases, and each phrase names a translation
key for its line, the phrases that may follow it, and the script calls and info portions (story flags) that gate it or
run after it.

The crate does not run dialog scripts or simulate game conditions.

## Read one file

```rust
use xrf_dialog::DialogFile;

fn main() -> xrf_error::XrfResult {
  let file = DialogFile::read_from_bytes(
    br#"<game_dialogs>
    <dialog id="greeting"><phrase_list>
      <phrase id="0"><text>greeting_text</text><next>1</next></phrase>
      <phrase id="1"><text>reply_text</text></phrase>
    </phrase_list></dialog>
  </game_dialogs>"#,
  )?;

  let dialog = file.find_dialog("greeting").expect("greeting dialog");

  assert_eq!(dialog.find_phrase("0").unwrap().list_next(), ["1"]);
  assert_eq!(dialog.find_phrase("1").unwrap().get_text(), Some("reply_text"));
  assert!(file.get_issues().is_empty());

  Ok(())
}
```

- Phrase ids are labels within one dialog. Phrase `0` is the entry phrase.
- `next` links keep their document order, which is the order the player sees the choices in.
- A phrase's text is a translation key, and an empty `<text>` reads as no key. Only a project resolves keys to lines.
- Every child element is kept in order as a `DialogElement` with its written name and a `DialogElementKind`, so an
  unknown element is reported and not lost.
- Phrases may sit inside a `phrase_list` or directly under their dialog; `is_in_phrase_list` records which.

### Encoding and source ranges

`DialogFile` keeps its decoded source, the encoding and any byte order mark, so a rewrite can reproduce the same bytes.
The encoding is that of a UTF-8 byte order mark, else of the XML declaration, else Windows-1251. UTF-16 is refused.

Dialog, phrase, element and issue ranges are byte offsets into the decoded source, not into the original file.

## Open a project

Choose a `DialogProjectMode`, build a `DialogProjectLayout`, then call `DialogProject::open` with the roots, or
`from_search` over a search you already mounted. Files are read through the VFS, archived ones included.

```rust,no_run
use xrf_dialog::{DialogProject, DialogProjectLayout, DialogProjectMode};
use xrf_vfs::{XrayMountMode, XrayRoots};

fn main() -> xrf_error::XrfResult {
  let roots = XrayRoots::one("gamedata".into(), XrayMountMode::Directory);
  let layout = DialogProjectLayout::new(DialogProjectMode::Gamedata);
  let project = DialogProject::open(&roots, &layout)?;

  println!(
    "{} dialogs; {} findings",
    project.sum_dialogs(),
    project.get_findings().len()
  );

  Ok(())
}
```

Both modes read dialogs from `configs\gameplay`. The mode only decides where the text comes from:

| Mode                 | Text source                                      |
| -------------------- | ------------------------------------------------ |
| `Gamedata` (default) | The per-language string tables in `configs\text` |
| `Source`             | XRF's translation JSON under `translations`      |

- The layout's optional prefixes override these locations, and `is_text_skipped` leaves the text unread.
- `DialogProjectMode::detect` and `detect_in` suggest a mode from the roots' contents. The layout you pass still
  decides.
- `open` fails when the roots hold no dialog files under the prefix.
- `from_listed` reads exactly the dialog files a `DialogListedFiles` names, as the engine reads the `system.ltx` lists.

### Query a project

- `get_files` and `get_findings` give the parsed files and their problems.
- `describe` summarizes the project. `describe_dialog` returns one conversation with its lines resolved.
- A dialog is addressed by file and id, because several files may declare one id. `list_files_declaring` names them.
- `list_references` lists the dialog and phrase elements a predicate accepts, such as every script call. A condition on
  the entry phrase is marked ignored unless some phrase leads back to it, because only then does the engine read it.
- `is_editable`, on a file or the whole project, says whether it can be written back. An archived file cannot.

Lines resolve in the language you name, or in the tree's first one, since a project may not ship English. A language the
tree does not hold resolves no line. A key defined in two text files resolves to the last one read, as in the engine's
string table.

## Find who offers a dialog

`DialogPartners` reads the character descriptions, profiles and info portions beside the dialogs. It lists the dialogs
that reach the actor when it talks to an NPC of a given profile, as `CActor::UpdateAvailableDialogs` gathers them.
Characters and profiles are the `SpecificCharacter` and `CharacterProfile` of `xrf-character`.

```rust,no_run
use xrf_dialog::{DialogPartners, DialogProject, DialogProjectLayout};
use xrf_vfs::{XrayMountMode, XrayRoots};

fn main() -> xrf_error::XrfResult {
  let roots = XrayRoots::one("gamedata".into(), XrayMountMode::Directory);
  let project = DialogProject::open(&roots, &DialogProjectLayout::default())?;
  let partners = DialogPartners::from_project(&project)?;
  let profile = partners.find_profile("zat_b33_stalker_snag").expect("a profile");

  for (dialog, offers) in partners.list_offers(profile) {
    println!("{dialog}: {offers:?}");
  }

  Ok(())
}
```

- A profile resolves to its pinned character, or to every character its class may pick. The engine picks one of them at
  spawn, so the offers are a superset.
- Offers list start dialogs first, then the characters' actor dialogs, then dialogs opened by info portions. A dialog
  reached two ways lists both.
- `from_search` chooses files by name (`character_desc*`, `npc_profile*`, `info_*`); a file another one includes is read
  only through it. `from_listed` reads the listed files, and `from_project` chooses as the project did.
- `#include` lines are expanded relative to `configs`, the engine's `$game_config$`.

## Issues, findings and errors

Content the schema does not describe never fails a read. `DialogFile::get_issues` reports:

- unknown elements and attributes;
- a `dialog` or `phrase` without an id, which is skipped;
- a `priority` that is not an integer; the dialog is kept without one.

A dialog with no phrases is valid: a script may build them at runtime.

A project turns problems into `DialogFinding`s and keeps reading:

| Rule                                       | Problem                                                              |
| ------------------------------------------ | -------------------------------------------------------------------- |
| `dialog.schema`                            | An issue of a readable file                                          |
| `dialog.unreadable`                        | A file the engine cannot read either                                 |
| `dialog.unmodelled`                        | A file only the engine reads, such as one with dialogs in an include |
| `dialog.text.*`, `dialog.text-unreadable`  | A problem of the text tree                                           |
| `dialog.partner-unreadable`                | An unreadable partner file                                           |
| `dialog.partner-duplicate`                 | A repeated id; the engine keeps the first                            |
| `dialog.missing`, `dialog.partner-missing` | A listed file the tree does not hold                                 |

File, encoding and XML failures of a single document return `Err`.

## Checks

Run `cargo test --locked -p xrf-dialog` from the repository root.
