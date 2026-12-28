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
    { text: "Commands", generated: { directory: "cli", omit: ["command-groups", "shared-options"] } },
  ],
};
