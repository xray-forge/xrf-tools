import { bytesToWholeMegabytes } from "@xrf/format";
import { EArchiveVolumeFormat } from "@xrf/ipc/types/xrf-archive";
import { ArchivePackConfig, EArchivePackMode, EArchiveVolumeExtension } from "@xrf/ipc/types/xrf-archive-pack";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement } from "react";

import { ArchiveRunConfirmSummary } from "@/core/archive/components/config-editor/ArchiveRunConfirmSummary";
import { HEADER_ENTRY_POINT, readHeaderValue } from "@/core/archive/lib/header";
import { ARCHIVE_VOLUME_FORMAT, ARCHIVE_VOLUME_SUFFIX } from "@/core/archive/lib/volume-options";
import { isWholeDirectory } from "@/tools/archives-packer/lib/pack-config";

import { PackerDirectoryChips } from "./PackerDirectoryChips";

interface IPackerConfirmSummaryProps extends BaseComponentProps {
  config: ArchivePackConfig;
  /** Volumes of this set the destination already holds, which packing refuses to replace unasked. */
  publishedVolumes: ReadonlyArray<string>;
  /** Keys of the header the volumes will not hold, as the backend answers. */
  unstoredHeaderKeys: ReadonlyArray<string>;
  isForced: boolean;
  onForceChange: (isForced: boolean) => void;
}

/**
 * What a pack run is about to do, read from the configuration it will be given.
 *
 * Shown before packing because the selection rules are easy to get wrong in ways that only surface as a missing file
 * in game.
 */
export function PackerConfirmSummary({
  "data-testid": dataTestId = "packer-confirm-summary",
  id,
  className,
  config,
  publishedVolumes,
  unstoredHeaderKeys,
  isForced,
  onForceChange,
}: IPackerConfirmSummaryProps): ReactElement {
  const entryPoint: Nullable<string> = readHeaderValue(config.header, HEADER_ENTRY_POINT);
  const isXrfdb: boolean = ARCHIVE_VOLUME_FORMAT[config.volumeExtension] === EArchiveVolumeFormat.XRFDB;
  const volumeName: string = `${config.name}.${ARCHIVE_VOLUME_SUFFIX[config.volumeExtension]}`;

  return (
    <ArchiveRunConfirmSummary
      data-testid={dataTestId}
      id={id}
      className={className}
      publishedVolumes={publishedVolumes}
      unstoredHeaderKeys={unstoredHeaderKeys}
      replaceWarning={
        `The output directory already holds ${publishedVolumes.length} volume(s) of ${volumeName}. ` +
        "Packing writes over them and cannot put them back if it stops partway."
      }
      isForced={isForced}
      onForceChange={onForceChange}
    >
      <EditorPanelProperty label={"Source"} value={config.source} isMonospace isInline />

      <EditorPanelProperty label={"Output"} value={config.destination} isMonospace isInline />

      <EditorPanelProperty
        label={"Volumes"}
        value={
          <>
            <span className={"monospace"}>{volumeName}</span>,{" "}
            {config.maxVolumeSize === null
              ? "never split"
              : `splitting every ${bytesToWholeMegabytes(config.maxVolumeSize)} MB`}
          </>
        }
        isInline
      />

      <EditorPanelProperty
        label={"Contents"}
        value={
          isWholeDirectory(config) ? (
            "Everything under the source directory"
          ) : (
            <Stack spacing={0.5}>
              {config.includeDirectories.length ? (
                <PackerDirectoryChips directories={config.includeDirectories} recursiveSuffix={" and below"} />
              ) : null}
              {config.includeFiles.length ? <span>{config.includeFiles.join(", ")}</span> : null}
            </Stack>
          )
        }
        isInline
      />

      {config.excludeDirectories.length || config.excludeExtensions.length ? (
        <EditorPanelProperty
          label={"Excluding"}
          value={
            <Stack spacing={0.5}>
              {config.excludeDirectories.length ? (
                <PackerDirectoryChips directories={config.excludeDirectories} recursiveSuffix={" and below"} />
              ) : null}
              {config.excludeExtensions.length ? <span>{config.excludeExtensions.join(", ")}</span> : null}
            </Stack>
          }
          isInline
        />
      ) : null}

      <EditorPanelProperty
        label={"Compression"}
        value={
          (config.mode === EArchivePackMode.STORE
            ? "Stored, nothing compressed"
            : isXrfdb
              ? "LZ4 where it shrinks a file by an eighth"
              : "Compressed where the engine expects it") +
          (config.isWithSkipList ? ", editor leftovers skipped" : ", keeping editor leftovers")
        }
        isInline
      />

      <EditorPanelProperty
        label={"Mounts at"}
        value={entryPoint ?? <span className={"text-text-secondary"}>Not set</span>}
        isMonospace={entryPoint !== null}
        isInline
      />

      {/* Only the engine reads an archive without a header as encrypted: it never reads an xrfdb one at all. */}
      {entryPoint || config.volumeExtension === EArchiveVolumeExtension.XDB || isXrfdb ? null : (
        <Alert severity={"error"}>
          Without an entry point the engine reads these as encrypted Shadow of Chernobyl archives.
        </Alert>
      )}
    </ArchiveRunConfirmSummary>
  );
}
