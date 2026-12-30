import { EToolId, IToolHelp } from "@/core/routing/tool";

export const XRAY_SPAWN_UNPACKER_HELP: IToolHelp = {
  summary:
    "Extract a packed `.spawn` file into a directory of chunks for inspection or editing outside the application. " +
    "Use the spawn packer to turn those chunks back into a packed file.",
  workflow: [
    "Choose the packed `.spawn` file as `Source`.",
    "Choose a `Destination` directory and select `Unpack`.",
    "Follow the progress and read the result before working with the extracted chunks.",
  ],
  nuances: [
    "The destination starts with the unpacker's default output directory and can be changed.",
    "Cancellation stops before writing. A write already in progress finishes.",
  ],
  limitations: [
    "A destination directory already there is written into only once you agree, replacing files of matching names. " +
      "Use a separate directory for each spawn you unpack.",
    "This extracts spawn chunks, not archive contents or an entire gamedata tree.",
  ],
  relatedTools: [EToolId.XRAY_SPAWN_PACKER, EToolId.XRAY_SPAWN_EDITOR],
};
