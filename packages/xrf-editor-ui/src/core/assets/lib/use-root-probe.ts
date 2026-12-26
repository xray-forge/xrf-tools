import { assetsCommands } from "@xrf/ipc/commands/assets";
import { XrayRootProbe } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { useEffect, useState } from "react";

import { describeRootProbe } from "./root-probe";

/**
 * Describes in one line what the backend recognizes in a directory picked as an asset root.
 *
 * It reveals a wrong directory, such as one a level above the installation. A failed probe reports nothing.
 *
 * @param path - Directory to describe, or `null` when the field is empty.
 * @returns The description, or `null` while it is unknown, the field is empty or the probe failed.
 */
export function useRootProbe(path: Nullable<string>): Nullable<string> {
  const [fact, setFact] = useState<Nullable<string>>(null);

  useEffect(() => {
    if (!path) {
      setFact(null);

      return;
    }

    let isCurrent: boolean = true;

    assetsCommands
      .probeRoot(path)
      .then((probe: XrayRootProbe) => isCurrent && setFact(describeRootProbe(probe)))
      .catch(() => isCurrent && setFact(null));

    return () => {
      isCurrent = false;
    };
  }, [path]);

  return fact;
}
