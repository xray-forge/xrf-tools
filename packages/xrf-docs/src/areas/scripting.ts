import type { IArea } from "#/areas/area";

export const SCRIPTING_AREA: IArea = {
  id: "scripting",
  title: "Scripting",
  sidebar: [
    {
      text: "Scripting",
      items: [{ text: "Overview", link: "/scripting/" }],
    },
    {
      text: "Reference",
      items: [
        { text: "Functions", link: "/scripting/functions" },
        { text: "Events", link: "/scripting/events" },
        { text: "Objects", link: "/scripting/objects" },
      ],
    },
  ],
};
