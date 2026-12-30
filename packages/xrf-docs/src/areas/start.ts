import type { IArea } from "#/areas/area";

export const START_AREA: IArea = {
  id: "start",
  title: "Start",
  sidebar: [
    {
      text: "Getting started",
      items: [
        { text: "Introduction", link: "/start/" },
        { text: "Installation", link: "/start/installation" },
        { text: "Game files", link: "/start/game-files" },
        { text: "LTX files", link: "/start/ltx-files" },
      ],
    },
  ],
};
