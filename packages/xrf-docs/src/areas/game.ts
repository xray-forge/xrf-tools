import type { IArea } from "#/areas/area";

export const GAME_AREA: IArea = {
  id: "game",
  title: "Game",
  sidebar: [
    {
      text: "Game",
      items: [
        { text: "Overview", link: "/game/" },
        { text: "Getting started", link: "/game/getting-started" },
        { text: "Controls", link: "/game/controls" },
        { text: "Saves and files", link: "/game/files" },
        { text: "Game data", link: "/game/game-data" },
        { text: "Developer tools", link: "/game/developer-tools" },
        { text: "Automation", link: "/game/automation" },
      ],
    },
    {
      text: "Scripting",
      items: [
        { text: "Overview", link: "/game/scripting/" },
        { text: "Quests", link: "/game/scripting/quests" },
        { text: "Conditions", link: "/game/conditions" },
        { text: "Functions", link: "/game/scripting/functions" },
        { text: "Events", link: "/game/scripting/events" },
        { text: "Objects", link: "/game/scripting/objects" },
      ],
    },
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
        { text: "Environment variables", link: "/game/environment-variables" },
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
        { text: "Bridge reads", link: "/game/bridge-reads" },
      ],
    },
  ],
};
