# The .xrfdb format

`.xrfdb` is a second archive format, smaller than `.db`. The CLI, the [editor](/editor/) and the [game](/game/) read it.

::: danger X-Ray engines do not read `.xrfdb`

Call of Pripyat, OpenXRay and Anomaly skip such an archive without an error, and start with its files missing. Pack
`.db` for them.

:::

## Pack it

Add `--xrfdb` to [`archive pack`](/cli/archive/pack) or [`archive pack-patch`](/cli/archive/pack-patch):

```powershell
xrf-cli archive pack ./gamedata --dest ./xrfdb --name gamedata --xrfdb
xrf-cli archive verify ./xrfdb
```

All other `archive` commands read both formats.

## How it differs

|            | `.db`                                            | `.xrfdb`                                                          |
| ---------- | ------------------------------------------------ | ----------------------------------------------------------------- |
| Compressed | Files of the kinds the engine expects compressed | Every file that gets at least an eighth smaller                   |
| Size       | Up to 1900 MB, then a second archive             | One archive of any size, unless you give `--max-size`             |
| Header     | All entries                                      | Only `entry_point`. A warning names the entries that are left out |
| Checksum   | Compressed files are checked at every read       | Checked only when the CLI verifies or unpacks the archive         |

The game does not notice a damaged file in an `.xrfdb`, so run `archive verify` after you copy one.

## Do not mix the formats

One game must not have both formats: the CLI, the editor and the game refuse to read it. For the same reason, you cannot
pack `.xrfdb` into a directory that has `.db` archives, not even with `--force`. A patch must have the format of the
game it is for.

Files outside archives still come before those in archives, whatever the format.

## What it saves

This is the same 5.5 GB of `gamedata` in each form, with the time the game takes to open the level `zaton`. Nothing was
cached, and the computer was an Apple M3 Pro with an internal SSD:

| Form                | Size    | Time to open the level |
| ------------------- | ------- | ---------------------- |
| Files, not packed   | 5.50 GB | 1.33 s                 |
| `.db`               | 5.27 GB | 1.33 s                 |
| `.xrfdb`            | 3.79 GB | 1.30 s                 |
| `.xrfdb`, `--store` | 5.22 GB | 1.26 s                 |

The times differ by no more than repeated runs do, so choose `.xrfdb` for its size, not for speed. Packing it takes
longer: about 14 seconds here, where `.db` took 3 to 5.
