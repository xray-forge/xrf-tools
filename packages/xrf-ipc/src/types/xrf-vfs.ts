// Auto-generated rust bindings. Do not edit it manually.

/** Asset resolved by a mount: its engine identity and the container that holds it. */
export type XrayAsset = {
  /** Lower-case, backslash-separated engine identity, including the mount's logical base. */
  logicalPath: XrayLogicalPath;
  /** Physical container that holds the asset. */
  container: XrayAssetContainer;
};

/** Every `kind` the `XrayAssetContainer` union is told apart by, so a switch or a comparison names one. */
export enum EXrayAssetContainer {
  /** Loose file at `relative_path` below `root`; the root identifies the winning overlay. */
  DIRECTORY = "directory",
  /** Archive entry; `path` is the volume file that holds this copy, not the root of its set. */
  ARCHIVE = "archive",
}

/** Physical container of a located asset. */
export type XrayAssetContainer =
  /** Loose file at `relative_path` below `root`; the root identifies the winning overlay. */
  | { kind: "directory"; root: string; relativePath: string }
  /** Archive entry; `path` is the volume file that holds this copy, not the root of its set. */
  | { kind: "archive"; path: string };

/** Asset kind inferred from the extension or recognized suffix of a logical path. */
export enum EXrayAssetType {
  AI = "ai",
  ANM = "anm",
  C_FORM = "cForm",
  DDS = "dds",
  DM = "dm",
  EFD = "efd",
  ENV_MOD = "envMod",
  FOG_VOL = "fogVol",
  GAME = "game",
  GEOM = "geom",
  GEOM_X = "geomX",
  HOM = "hom",
  INI = "ini",
  LEVEL = "level",
  LIGHTS = "lights",
  LTX = "ltx",
  MISC = "misc",
  OGF = "ogf",
  OGG = "ogg",
  OGM = "ogm",
  OMF = "omf",
  PPE = "ppe",
  PS_STATIC = "psStatic",
  SND_STATIC = "sndStatic",
  SOM = "som",
  SCRIPT = "script",
  SEQ = "seq",
  SHADER = "shader",
  SPAWN = "spawn",
  THM = "thm",
  WALLMARKS = "wallmarks",
  DETAILS = "details",
  XR_PACK = "xrPack",
}

/** Every `EXrayAssetType` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayAssetType = `${EXrayAssetType}`;

/** X-Ray logical path: lower case, backslash separated, with no empty, `.` or `..` component and no colon. */
export type XrayLogicalPath = string;

/** Way a host path is turned into mounts. */
export enum EXrayMountMode {
  /**
   * Mount the path as an installation when it declares one, else as a volume or volume set when it is one, else as a
   * complete root.
   */
  AUTO = "auto",
  /** Mount the path as a complete X-Ray root, ignoring any fsgame file in it. */
  DIRECTORY = "directory",
  /** Mount one archive volume, or every volume beneath a directory, each on its own. */
  VOLUMES = "volumes",
  /** Mount everything the path's fsgame file declares, failing without one. */
  INSTALLATION = "installation",
  /** Mount the nearest installation at or above the path, or the path as a loose root when there is none. */
  CONTAINING_INSTALLATION = "containingInstallation",
}

/** Every `EXrayMountMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayMountMode = `${EXrayMountMode}`;

/** Two files of one source that share an engine identity. */
export type XrayPathCollision = {
  /** Engine identity both files normalize to. */
  logicalPath: XrayLogicalPath;
  /** File that lookups find. */
  kept: string;
  /** File no lookup can reach, because `kept` has the same identity. */
  unreachable: string;
};

/** Every `kind` the `XrayResolution` union is told apart by, so a switch or a comparison names one. */
export enum EXrayResolution {
  /** The reference resolved. */
  RESOLVED = "resolved",
  /** The reference did not resolve, but its fallback did. */
  SUBSTITUTED = "substituted",
  /** Nothing resolved in any search path; `roots` lists those searched. */
  MISSING = "missing",
  /** Nothing was searched: the search has no search path, or none selects a mounted source. */
  NO_SCOPE = "noScope",
  /** The reference is not a valid lookup, so nothing was searched. */
  REJECTED = "rejected",
}

/** Outcome of one reference lookup. */
export type XrayResolution =
  /** The reference resolved. */
  | { kind: "resolved"; searchPath: string; assets: Array<XrayAsset> }
  /** The reference did not resolve, but its fallback did. */
  | { kind: "substituted"; searchPath: string; fallback: string; assets: Array<XrayAsset> }
  /** Nothing resolved in any search path; `roots` lists those searched. */
  | { kind: "missing"; roots: Array<string> }
  /** Nothing was searched: the search has no search path, or none selects a mounted source. */
  | { kind: "noScope" }
  /** The reference is not a valid lookup, so nothing was searched. */
  | { kind: "rejected"; reason: string };

/**
 * Project revision of the change that last affected an input. Zero means unchanged since it was mounted, as archived
 * entries always are. Serialized as a bare number.
 */
export type XrayRevision = number;

/** Place to read from, and the way it becomes mounts. */
export type XrayRoot = {
  /** Host path, kept native rather than rendered as text. */
  path: string;
  /** Way this path becomes mounts, `Auto` by default. */
  mode?: XrayMountMode;
};

/** Kind of a probed path. */
export enum EXrayRootKind {
  /** The path declares an installation with an fsgame file. */
  INSTALLATION = "installation",
  /** The path is one archive volume, or a directory of them. */
  VOLUMES = "volumes",
  /** The path is a directory holding content an engine would load. */
  ROOT = "root",
  /** The path is a directory, but nothing beneath it looks like game data. */
  UNRECOGNIZED = "unrecognized",
  /** Nothing is there, or it cannot be inspected. */
  MISSING = "missing",
}

/** Every `EXrayRootKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayRootKind = `${EXrayRootKind}`;

/** Description of a path before it is mounted. */
export type XrayRootProbe = {
  /** Detected kind of the path. */
  kind: XrayRootKind;
  /** Well-known directories found directly beneath the path. */
  evidence: Array<string>;
  /** Number of sources the path plans into; zero when it plans into none or cannot be planned. */
  mounts: number;
  /** Reason the path cannot be planned, such as volumes of two formats; `None` when it can. */
  error: string | null;
};

/** Places to read from: an optional asset, then ordered roots. */
export type XrayRoots = {
  /** Host path of an asset whose own X-Ray root and installation are searched first. */
  asset: string | null;
  /** Roots searched after the asset's own, in this order. */
  roots: Array<XrayRoot>;
};

/** Kind of storage behind a mount. */
export enum EXraySourceKind {
  /** Loose files under a directory. */
  DIRECTORY = "directory",
  /** Entries inside a set of archive volumes. */
  ARCHIVE = "archive",
}

/** Every `EXraySourceKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XraySourceKind = `${EXraySourceKind}`;
