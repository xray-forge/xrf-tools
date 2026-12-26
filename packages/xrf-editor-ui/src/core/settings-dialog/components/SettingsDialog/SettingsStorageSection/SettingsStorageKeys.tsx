import { formatBytes } from "@xrf/format";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { Stack } from "@xrf/ui/layout/stack";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeKeyCount, IStorageEntry } from "./SettingsStorageSection.utils";

/**
 * Most keys listed.
 */
const KEY_LIMIT: number = 256;

interface ISettingsStorageKeysProps {
  entries: ReadonlyArray<IStorageEntry>;
}

/**
 * List of stored keys with their sizes, in the given order.
 */
export function SettingsStorageKeys({ entries }: ISettingsStorageKeysProps): ReactElement {
  const listed: ReadonlyArray<IStorageEntry> = entries.slice(0, KEY_LIMIT);

  return (
    <DetailSection
      title={"Keys"}
      description={"Every key and what it occupies, largest first."}
      fact={describeKeyCount(entries.length)}
    >
      <Stack className={"mt-2"}>
        {listed.map((it: IStorageEntry) => (
          <div key={it.key} className={"flex gap-4 py-0.5"}>
            <Typography className={"monospace min-w-0 grow wrap-anywhere"}>{it.key}</Typography>

            <Typography className={"shrink-0 text-text-secondary"} variant={"caption"}>
              {formatBytes(it.size)}
            </Typography>
          </div>
        ))}

        {entries.length > listed.length ? (
          <Typography className={"mt-2 text-text-secondary"} variant={"caption"}>
            {`${entries.length - listed.length} more not listed.`}
          </Typography>
        ) : null}
      </Stack>
    </DetailSection>
  );
}
