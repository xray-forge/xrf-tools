import { ArchivePatchConfig, EArchivePackMode, EArchiveVolumeExtension } from "@xrf/ipc/types/xrf-archive-pack";

import { DEFAULT_HEADER } from "@/core/archive/lib/header";

/**
 * Configuration the editor opens when the backend's patching defaults cannot be read.
 */
export const FALLBACK_PATCH_CONFIG: ArchivePatchConfig = {
  input: "",
  target: null,
  destination: "",
  name: "patch",
  include: [],
  ignore: [],
  excludeExtensions: [],
  header: DEFAULT_HEADER,
  mode: EArchivePackMode.COMPRESS,
  // With null the format decides, which for a `.db` set is the largest volume the engine opens.
  maxVolumeSize: null,
  volumeExtension: EArchiveVolumeExtension.DB,
};
