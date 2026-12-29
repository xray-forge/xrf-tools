# Editor

The editor is a Windows desktop application for browsing and editing X-Ray game files.

<div>
  <video
    autoplay
    loop
    muted
    playsinline
    oncanplay="this.controls = true"
    width="1272"
    height="716"
    poster="/images/xrf-editor-levels.webp"
    src="/images/xrf-editor-levels.mp4"
    aria-label="The list of tools, then flights over five levels in the level viewer"
  ></video>
</div>

## Tools

| Files            | What you can do                                                  |
| ---------------- | ---------------------------------------------------------------- |
| Archives         | Browse, unpack and pack archives, or pack changes as a patch     |
| Configs          | Browse, format and check LTX configs                             |
| Script exports   | Browse the script functions that TypeScript code declares        |
| Models           | Preview models in 3D and arrange their animations into sequences |
| Textures         | Browse textures, edit their descriptors and create bump maps     |
| Icons            | Edit and pack the sheet of inventory icons                       |
| Levels           | View, decompile and compile levels                               |
| Spawn files      | Browse, edit, unpack, pack and build spawn files                 |
| Translations     | Edit, import, build, format and check translations               |
| Whole `gamedata` | Check, decompile and compile the unpacked files of a game        |

Each tool has its own help in the editor.

::: warning Back up your files
Saving, formatting, packing and unpacking can overwrite existing files. Keep a copy of the originals.
:::

For repeated and automated work, use the [CLI](/cli/).
