import { EArchiveVolumeFormat } from "@xrf/ipc/types/xrf-archive";
import { ArchivePackConfig, EArchivePackMode, EArchiveVolumeExtension } from "@xrf/ipc/types/xrf-archive-pack";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { FormRow } from "@xrf/ui/form/row";
import { TextField } from "@xrf/ui/input";
import { Stack } from "@xrf/ui/layout/stack";
import { MenuItem } from "@xrf/ui/menu";
import { ChangeEvent, ReactElement, useId } from "react";

import { ARCHIVE_VOLUME_FORMAT, ARCHIVE_VOLUME_SUFFIX } from "@/core/archive/lib/volume-options";

type ArchiveVolumeOptions = Pick<ArchivePackConfig, "mode" | "volumeExtension">;

function describeVolumeSize(maxMegabytes: Nullable<number>, defaultMegabytes: Nullable<number>): string {
  if (maxMegabytes !== null) {
    return `Megabytes before a new volume starts, up to ${maxMegabytes}`;
  }

  return defaultMegabytes === null
    ? "Megabytes before a new volume starts; left empty, the set is one volume"
    : "Megabytes before a new volume starts, of any size";
}

interface IArchiveVolumeOptionsFieldsProps extends BaseComponentProps {
  config: ArchiveVolumeOptions;
  /** The most a volume may be in megabytes, or null for a format no engine limit holds for. */
  maxVolumeSizeMegabytes: Nullable<number>;
  /** The ceiling an empty field leaves in megabytes, or null for one volume. */
  defaultVolumeSizeMegabytes: Nullable<number>;
  volumeSize: string;
  volumeSizeError: Nullable<string>;
  isDisabled?: boolean;
  onVolumeSizeChange: (value: string) => void;
  onChange: (patch: Partial<ArchiveVolumeOptions>) => void;
}

/** Common write options for packed archives and patches. */
export function ArchiveVolumeOptionsFields({
  "data-testid": dataTestId = "archive-volume-options-fields",
  id,
  className,
  config,
  maxVolumeSizeMegabytes,
  defaultVolumeSizeMegabytes,
  volumeSize,
  volumeSizeError,
  isDisabled,
  onVolumeSizeChange,
  onChange,
}: IArchiveVolumeOptionsFieldsProps): ReactElement {
  const generatedId: string = useId();
  const controlId: string = id ?? generatedId;

  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={2}>
      <FormRow
        label={"Compression"}
        description={
          ARCHIVE_VOLUME_FORMAT[config.volumeExtension] === EArchiveVolumeFormat.XRFDB
            ? "Compressed packs every file LZ4 shrinks by an eighth or more and stores the rest"
            : "Compressed packs what the engine expects compressed and stores the rest"
        }
        controlId={`${controlId}-mode`}
      >
        <TextField
          id={`${controlId}-mode`}
          size={"small"}
          fullWidth
          select
          disabled={isDisabled}
          value={config.mode}
          onChange={(event: ChangeEvent<HTMLInputElement>) =>
            onChange({ mode: event.target.value as ArchiveVolumeOptions["mode"] })
          }
        >
          <MenuItem value={EArchivePackMode.COMPRESS}>Compressed</MenuItem>
          <MenuItem value={EArchivePackMode.STORE}>Stored only</MenuItem>
        </TextField>
      </FormRow>

      <FormRow
        label={"Volume size"}
        description={describeVolumeSize(maxVolumeSizeMegabytes, defaultVolumeSizeMegabytes)}
        controlId={`${controlId}-volume-size`}
        error={volumeSizeError}
      >
        <TextField
          id={`${controlId}-volume-size`}
          size={"small"}
          fullWidth
          type={"number"}
          disabled={isDisabled}
          value={volumeSize}
          error={Boolean(volumeSizeError)}
          placeholder={defaultVolumeSizeMegabytes === null ? "One volume" : String(defaultVolumeSizeMegabytes)}
          slotProps={{ htmlInput: { min: 1, max: maxVolumeSizeMegabytes ?? undefined } }}
          onChange={(event: ChangeEvent<HTMLInputElement>) => onVolumeSizeChange(event.target.value)}
        />
      </FormRow>

      <FormRow
        label={"Extension"}
        description={
          "An xdb archive is never mistaken for an encrypted Shadow of Chernobyl one; " +
          "an xrfdb archive loads faster, read by these tools and the native game alone"
        }
        controlId={`${controlId}-extension`}
      >
        <TextField
          id={`${controlId}-extension`}
          size={"small"}
          fullWidth
          select
          disabled={isDisabled}
          value={config.volumeExtension}
          onChange={(event: ChangeEvent<HTMLInputElement>) =>
            onChange({ volumeExtension: event.target.value as ArchiveVolumeOptions["volumeExtension"] })
          }
        >
          <MenuItem value={EArchiveVolumeExtension.DB}>{ARCHIVE_VOLUME_SUFFIX[EArchiveVolumeExtension.DB]}</MenuItem>
          <MenuItem value={EArchiveVolumeExtension.XDB}>{ARCHIVE_VOLUME_SUFFIX[EArchiveVolumeExtension.XDB]}</MenuItem>
          <MenuItem value={EArchiveVolumeExtension.XRFDB}>
            {ARCHIVE_VOLUME_SUFFIX[EArchiveVolumeExtension.XRFDB]}
          </MenuItem>
        </TextField>
      </FormRow>
    </Stack>
  );
}
