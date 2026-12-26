import { ArchiveReadResult } from "@xrf/ipc/types/xrf-archive";
import { ArchiveFileDescription, AudioDescriptor, ImageDescriptor } from "@xrf/ipc/types/xrf-editor-archives";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { EPathEntryKind } from "@xrf/path";

import { IArchiveEntry } from "./entry";

/**
 * Current selection of the explorer.
 */
export type TArchiveSelection =
  | { kind: "none" }
  | { kind: EPathEntryKind.FILE; entry: IArchiveEntry }
  | { kind: EPathEntryKind.DIRECTORY; path: string };

/**
 * Bytes of one archived asset.
 *
 * The buffer is an `ArrayBuffer`, never shared memory, because `Blob` accepts nothing else.
 */
export type TArchiveBytes = Uint8Array<ArrayBuffer>;

/**
 * Content loaded for the current selection.
 *
 * A sound carries its session and name instead of bytes, because the application's audio plays it from the backend.
 */
export type TArchiveContent =
  | { kind: "text"; result: ArchiveReadResult }
  | { kind: "texture"; descriptor: AssetTextureDescriptor; bytes: TArchiveBytes }
  | { kind: "image"; descriptor: ImageDescriptor; bytes: TArchiveBytes }
  | { kind: "audio"; descriptor: AudioDescriptor; sessionId: SessionId; name: string }
  | { kind: "description"; description: ArchiveFileDescription };
