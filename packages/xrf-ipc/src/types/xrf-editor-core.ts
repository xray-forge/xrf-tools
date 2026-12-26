// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome, JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRevision } from "#/types/xrf-vfs";

/**
 * Change reported to every subscribed page after a commit, or after a derivation that finished later. It carries the
 * project revision and the open sessions that moved or could not.
 */
export type AssetChangeEvent = {
  revision: XrayRevision;
  sessions: Array<SessionChange>;
};

/** Every `kind` the `AssetSource` union is told apart by, so a switch or a comparison names one. */
export enum EAssetSource {
  /** File on disk, named by its filesystem path. */
  FILE = "file",
  /** Asset of the roots, named by its logical path such as `meshes\actors\stalker.ogf`. */
  ASSET = "asset",
}

/** Source of a document: a file on disk, read without a mount, or an asset of the roots, loose or archived. */
export type AssetSource =
  /** File on disk, named by its filesystem path. */
  | { kind: "file"; path: string }
  /** Asset of the roots, named by its logical path such as `meshes\actors\stalker.ogf`. */
  | { kind: "asset"; logicalPath: string };

/** Size and header facts of a located texture file. */
export type AssetTextureDescriptor = {
  /** File size in bytes, which is also the upload size of a block-compressed texture. */
  size: number;
  /** Header facts, absent when the bytes are not a readable DDS. */
  shape: AssetTextureShape | null;
};

/** Pixel layout a DDS header declares. */
export type AssetTextureShape = {
  width: number;
  height: number;
  /** Number of mipmap levels, one meaning no mip chain. */
  mipmapLevels: number;
  /** Format name from [`DdsMetadata::get_format_label`]. */
  format: string;
};

/**
 * Content identity: the XXH3-128 of its bytes, written as 32 lowercase hexadecimal digits.
 *
 * The same id always names the same content, so a page never fetches it twice.
 */
export type ContentId = string;

/**
 * Size and modification time of a file as it was read, so a save or reload can detect a later change. It is the VFS's
 * `XrayFileStamp` in the form the frontend carries.
 */
export type FileStamp = {
  size: number;
  /**
   * Modification time in milliseconds since the Unix epoch, or zero when the platform reports none, as on some network
   * mounts; only the size is compared then.
   */
  modifiedMs: number;
};

/** Job in the listing, running or recently finished. */
export type JobDescription = {
  id: string;
  /** Kind of work, named by the command that started the job. */
  kind: JobKind;
  /** Destinations and exclusion group the job holds exclusively, which explain a refused start. */
  leaseKeys: Array<string>;
  /** Request as the starting command described it; absent when it described nothing. */
  request: unknown | null;
  /** Whether cancellation was requested. The job can still be running, because it stops only at its next safe boundary. */
  isCancelRequested: boolean;
  /** Progress of a running job, or the last state of a finished one; absent while the job is in no phase. */
  progress: JobProgress | null;
  /** Outcome of the job; absent while it runs. */
  outcome: JobOutcome | null;
  /** Reason of a failure, when the job gave one. */
  error: string | null;
  /** Answer of the run; absent while the job runs and when it failed. */
  result: unknown | null;
  /** Run time of the job as the registry measured it, in milliseconds. */
  duration: number;
  /** Start time, in milliseconds since the Unix epoch. */
  startedAt: number;
};

/**
 * Kind of a job: its domain's plugin name, a dot and the operation, such as `archives.pack`.
 *
 * Each domain declares its kinds under `@jobs` in its `ipc/domains.rs`, which adds the plugin name, so two domains
 * cannot share a kind.
 */
export type JobKind = string;

/** Effect of one change on one open session. */
export type SessionChange = {
  sessionId: SessionId;
  /** Revision of the session's snapshot: the change's when the session moved, its previous one when it could not. */
  revision: XrayRevision;
  root: SessionRootChange;
  /**
   * Sorted names of the parts the session dropped, which a subscriber must fetch again. They were built from a changed
   * file or from the replaced value.
   */
  staleParts: Array<string>;
  /**
   * Whether a view drawn from the session must be rebuilt rather than updated: its value was derived again, or a part
   * named by `Session::with_view_parts` went stale.
   */
  isViewRenewed: boolean;
};

/**
 * Answer of a restore command: the snapshot a tool holds, or none.
 *
 * Commands return this type because Tauri Specta inlines `Option<SessionSnapshot<T>>` and leaves its `T` unbound,
 * while a named type is referenced with its parameter bound.
 */
export type SessionRestore<T> = SessionSnapshot<T> | null;

/** Every `kind` the `SessionRootChange` union is told apart by, so a switch or a comparison names one. */
export enum ESessionRootChange {
  /** No input of the value changed, so the next snapshot shares it. */
  KEPT = "kept",
  /** An input changed and the plugin derived the value again. */
  DERIVED = "derived",
  /**
   * An input changed and the plugin is deriving the value in the background. The session shows the old value until a
   * later event reports `Derived` or `Failed`.
   */
  DERIVING = "deriving",
  /** An input changed and nothing derives the value again, so the session keeps the old one. */
  STALE = "stale",
  /** Deriving the value again failed, so the session keeps its old snapshot. */
  FAILED = "failed",
}

/** Effect of a change on a session's value, the root every part derives from. */
export type SessionRootChange =
  /** No input of the value changed, so the next snapshot shares it. */
  | { kind: "kept" }
  /** An input changed and the plugin derived the value again. */
  | { kind: "derived" }
  /**
   * An input changed and the plugin is deriving the value in the background. The session shows the old value until a
   * later event reports `Derived` or `Failed`.
   */
  | { kind: "deriving" }
  /** An input changed and nothing derives the value again, so the session keeps the old one. */
  | { kind: "stale" }
  /** Deriving the value again failed, so the session keeps its old snapshot. */
  | { kind: "failed"; reason: string };

/** Address of the transport and the token every request must carry. */
export type TransportEndpoint = {
  /** Origin of the server, such as `http://127.0.0.1:52011`, to which a route's path is appended. */
  origin: string;
  /** Access token, sent as `Authorization: Bearer <token>`; new at every launch. */
  token: string;
};
