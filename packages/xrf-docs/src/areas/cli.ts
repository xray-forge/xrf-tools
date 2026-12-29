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
      ],
    },
    {
      text: "Guides",
      items: [
        {
          text: "Gamedata",
          collapsed: false,
          items: [
            { text: "Check gamedata", link: "/cli/guides/check-gamedata" },
            { text: "Checks and rules", link: "/cli/guides/gamedata-rules" },
            { text: "Find where a file comes from", link: "/cli/guides/find-files" },
            { text: "Edit gamedata as sources", link: "/cli/guides/gamedata-sources" },
            { text: "Compare gamedata", link: "/cli/guides/compare-gamedata" },
          ],
        },
        {
          text: "Levels",
          collapsed: false,
          items: [
            { text: "Inspect a level", link: "/cli/guides/inspect-level" },
            { text: "Decompile a level", link: "/cli/guides/decompile-level" },
            { text: "Build and compile a level", link: "/cli/guides/build-level" },
            { text: "Level compilers", link: "/cli/guides/level-compilers" },
          ],
        },
      ],
    },
    { text: "Commands", reference: { directory: "cli", omit: ["shared-options"] } },
  ],
};
