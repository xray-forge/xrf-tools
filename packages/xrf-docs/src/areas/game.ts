import type { IArea } from "#/areas/area";

export const GAME_AREA: IArea = {
  id: "game",
  title: "Game",
  sidebar: [{ text: "Game", items: [{ text: "Overview", link: "/game/" }] }],
};
