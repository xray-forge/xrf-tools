import type { IArea } from "#/areas/area";

export const GAME_AREA: IArea = {
  id: "game",
  title: "Game",
  sidebar: [
    { text: "Game", items: [{ text: "Overview", link: "/game/" }] },
    {
      text: "Reference",
      items: [
        {
          text: "Command line",
          link: "/game/command-line/",
          collapsed: true,
          items: [{ text: "Shared options", link: "/game/command-line/shared-options" }],
          reference: { directory: "game/command-line", omit: ["shared-options"] },
        },
        {
          text: "Console",
          link: "/game/console/",
          collapsed: true,
          items: [{ text: "General commands", link: "/game/console/general" }],
          reference: { directory: "game/console", omit: ["general"] },
        },
        {
          text: "Settings",
          link: "/game/settings/",
          collapsed: true,
          reference: { directory: "game/settings" },
        },
        {
          text: "Definitions",
          link: "/game/definitions/",
          collapsed: true,
          reference: { directory: "game/definitions" },
        },
        { text: "Script functions", link: "/game/script-functions" },
        { text: "Bridge reads", link: "/game/bridge-reads" },
      ],
    },
  ],
};
