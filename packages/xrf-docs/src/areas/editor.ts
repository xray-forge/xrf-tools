import type { IArea } from "#/areas/area";

export const EDITOR_AREA: IArea = {
  id: "editor",
  title: "Editor",
  sidebar: [{ text: "Editor", items: [{ text: "Overview", link: "/editor/" }] }],
};
