import { flowResult } from "@wirestate/mobx";
import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { ReactElement, useCallback, useMemo } from "react";

import { ReplaceConfirmDialog } from "@/core/jobs/components/ReplaceConfirmDialog";
import { IReplaceRetry, IReplaceRetryStart, useReplaceRetry } from "@/core/jobs/lib/use-replace-retry";
import { SPAWN_FILE_FILTERS } from "@/core/path/file-filters";
import { EToolId } from "@/core/routing/tool";
import { resolveOutputPath } from "@/core/settings/lib/output-path";
import { JobPickerForm } from "@/core/shell/chrome/JobPickerForm";
import { SpawnConversionOutcome } from "@/core/spawn/components/SpawnConversionOutcome";
import { SpawnConversionService } from "@/core/spawn/services/spawn-conversion.service";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";

interface ISpawnUnpackRequest {
  /** Packed spawn file. */
  source: string;
  /** Directory the chunks are written into. */
  destination: string;
}

/**
 * Form that unpacks a spawn file into editable chunks.
 */
export function XraySpawnUnpackerTool(): ReactElement {
  const conversionService: SpawnConversionService = useInjection(SpawnConversionService);
  const isLoading: boolean = conversionService.operation.isRunning;

  const source: IPathField = usePathField({
    tool: EToolId.XRAY_SPAWN_UNPACKER,
    id: "source",
    title: "Select spawn file",
    filters: SPAWN_FILE_FILTERS,
    isDisabled: isLoading,
  });

  const destination: IPathField = usePathField({
    tool: EToolId.XRAY_SPAWN_UNPACKER,
    id: "destination",
    title: "Select output directory",
    isDirectory: true,
    // The directory may not exist yet; an existing one is written into only after the user confirms.
    isSave: true,
    isDisabled: isLoading,
    seed: () => resolveOutputPath(EToolId.XRAY_SPAWN_UNPACKER),
  });

  const request: Nullable<ISpawnUnpackRequest> = useMemo(
    () => (source.value && destination.value ? { source: source.value, destination: destination.value } : null),
    [destination.value, source.value]
  );

  const unpack: IReplaceRetry<ISpawnUnpackRequest> = useReplaceRetry(
    useCallback(
      ({ request: submitted, isForced }: IReplaceRetryStart<ISpawnUnpackRequest>) =>
        flowResult(conversionService.unpack({ ...submitted, isForced })),
      [conversionService]
    )
  );

  return (
    <>
      <JobPickerForm
        operation={conversionService.operation}
        request={request}
        isSubmitDisabled={!source.isValid || !destination.isValid}
        title={"Unpack spawn file"}
        description={
          "Writes the file's chunks into the destination directory; into one already there, replacing files of the " +
          "same name, once you agree. Cancellation stops before writing; a write already started finishes."
        }
        submitLabel={"Unpack"}
        renderResult={(result) => <SpawnConversionOutcome result={result} />}
        onSubmit={unpack.run}
      >
        <PathFormRow
          isDisabled={isLoading}
          label={"Source"}
          description={"The packed *.spawn file to read"}
          field={source}
        />

        <PathFormRow
          isDisabled={isLoading}
          label={"Destination"}
          description={"Directory the unpacked chunks are written to"}
          field={destination}
        />
      </JobPickerForm>

      <ReplaceConfirmDialog retry={unpack} />
    </>
  );
}
