import type { IArea } from "#/areas/area";

export const CLI_AREA: IArea = {
  id: "cli",
  title: "CLI",
  sidebar: [
    {
      text: "CLI",
      items: [
        { text: "Overview", link: "/cli/" },
        { text: "Shared options", link: "/cli/shared-options" },
        { text: "Use in scripts", link: "/cli/guides/reports" },
      ],
    },
    {
      text: "Guides",
      items: [
        {
          text: "Archives",
          collapsed: true,
          items: [
            { text: "Look into archives", link: "/cli/guides/open-archives" },
            { text: "Pack archives", link: "/cli/guides/pack-archives" },
            { text: "Make a patch", link: "/cli/guides/pack-patch" },
            { text: "The .xrfdb format", link: "/cli/guides/xrfdb-archives" },
          ],
        },
        {
          text: "Gamedata",
          collapsed: true,
          items: [
            { text: "Check gamedata", link: "/cli/guides/check-gamedata" },
            { text: "Checks and rules", link: "/cli/guides/gamedata-rules" },
            { text: "Find where a file comes from", link: "/cli/guides/find-files" },
            { text: "Edit gamedata as sources", link: "/cli/guides/gamedata-sources" },
            { text: "Compare gamedata", link: "/cli/guides/compare-gamedata" },
          ],
        },
        {
          text: "Configs and texts",
          collapsed: true,
          items: [
            { text: "Find a value in the configs", link: "/cli/guides/inspect-configs" },
            { text: "Check and format configs", link: "/cli/guides/check-configs" },
            { text: "Configs with DLTX patches", link: "/cli/guides/dltx-patches" },
            { text: "Explore dialogs", link: "/cli/guides/inspect-dialogs" },
            { text: "Translate a game", link: "/cli/guides/translations" },
            { text: "List script exports", link: "/cli/guides/script-exports" },
          ],
        },
        {
          text: "Levels and spawns",
          collapsed: true,
          items: [
            { text: "Inspect a level", link: "/cli/guides/inspect-level" },
            { text: "Draw a map of a level", link: "/cli/guides/level-maps" },
            { text: "Decompile a level", link: "/cli/guides/decompile-level" },
            { text: "Build and compile a level", link: "/cli/guides/build-level" },
            { text: "Level compilers", link: "/cli/guides/level-compilers" },
            { text: "Build the game's spawn", link: "/cli/guides/build-spawn" },
            { text: "Edit a spawn", link: "/cli/guides/edit-spawn" },
          ],
        },
        {
          text: "Models and particles",
          collapsed: true,
          items: [
            { text: "Inspect and repair models", link: "/cli/guides/repair-models" },
            { text: "Edit a model", link: "/cli/guides/model-sources" },
            { text: "Edit motion files", link: "/cli/guides/edit-motions" },
            { text: "Edit particles", link: "/cli/guides/edit-particles" },
          ],
        },
        {
          text: "Textures and icons",
          collapsed: true,
          items: [
            { text: "Convert and crop textures", link: "/cli/guides/convert-textures" },
            { text: "Make a bump map", link: "/cli/guides/bump-maps" },
            { text: "Edit texture descriptors", link: "/cli/guides/texture-descriptors" },
            { text: "Draw icons from models", link: "/cli/guides/draw-icons" },
            { text: "Edit icon sheets", link: "/cli/guides/icon-sheets" },
          ],
        },
      ],
    },
    { text: "Commands", reference: { directory: "cli", omit: ["shared-options"] } },
  ],
};
