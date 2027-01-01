// Auto-generated rust bindings. Do not edit it manually.

import { AssetSource, AssetTextureDescriptor, FileStamp } from "#/types/xrf-editor-core";
import { JobOutcome } from "#/types/xrf-job";
import { XrayMaterialDescriptor } from "#/types/xrf-material-xray-import";
import { SessionId } from "#/types/xrf-session";
import { GenerateBumpFormat, TextureEncodingFormat, TextureEncodingQuality } from "#/types/xrf-texture";
import { XrayAsset, XrayRoots } from "#/types/xrf-vfs";

/** Rebuilding a texture from a source image. */
export const TEXTURES_JOB_BUILD = "textures.build" as const;

/** Weighing every candidate format against one texture. */
export const TEXTURES_JOB_COMPARE_ENCODINGS = "textures.compare-encodings" as const;

/** Generating a bump pair from a height map. */
export const TEXTURES_JOB_MAKE_BUMP = "textures.make-bump" as const;

/** Saving a node's descriptor, and its texture with it. */
export const TEXTURES_JOB_SAVE = "textures.save" as const;

/** Saving a texture under a new name. */
export const TEXTURES_JOB_SAVE_AS = "textures.save-as" as const;

/** Badges of a texture in the tree, read from its descriptor alone. */
export type TextureBadges = {
  /** Whether both halves of the declared bump pair resolve to the declared files. */
  isBumped: boolean;
  /** Whether the bump shader runs with a dummy or missing half, so the surface differs from the authored one. */
  isDegraded: boolean;
  /** Whether `LoadTHM` skips the whole descriptor, bump declaration included, because of its texture type. */
  isEngineSkipped: boolean;
  /** Whether a detail texture is named and at least one of the two flags enabling it is set. */
  isDetailAssociated: boolean;
  /** Whether the `.thm` exists but does not parse. */
  isUnreadable: boolean;
};

/** Descriptor setting this build does not apply. */
export type TextureBuildOmissionReport = {
  /** SDK name of the related descriptor field. */
  field: string;
  /** Reason the build does not apply it, for the user. */
  reason: string;
};

/** Result of a texture rebuild. */
export type TextureBuildOutcome = {
  /** Whether the texture was written, or the run was cancelled before it started. */
  outcome: JobOutcome;
  destination: string;
  /** Path of the `#` half with compression error and height; present only for a bump descriptor. */
  companion: string | null;
  /** Mean gloss of the pair, in `0..=1`; present only for a bump descriptor. */
  glossPower: number | null;
  /** Whether the gloss is too low for a visible specular response. */
  isGlossTooDark: boolean;
  /** Source width; the descriptor's own size is updated from it. */
  width: number;
  height: number;
  /** Mip levels written, counting the base. */
  mipmapLevels: number;
  /** Descriptor settings the build did not apply. */
  omissions: Array<TextureBuildOmissionReport>;
};

/** Format a bump pair can be generated in, with its renderer support. */
export type TextureBumpFormatEntry = {
  format: GenerateBumpFormat;
  /** Format name with the SDK's DXT name. */
  label: string;
  /** Support of a pair in this format across the renderers, as a sentence for a badge. */
  supportSummary: string;
  /** Whether any renderer is known to refuse the pair. */
  isRefusedAnywhere: boolean;
};

/** Every `kind` the `TextureBumpGloss` union is told apart by, so a switch or a comparison names one. */
export enum ETextureBumpGloss {
  /** Alpha of the height map, as in the SDK's bump source. */
  HEIGHT_ALPHA = "heightAlpha",
  /** One level for the whole surface, from 0 to 1. */
  CONSTANT = "constant",
  /** Path of a gloss mask, averaged across its colour channels. */
  MASK = "mask",
}

/** Gloss source of a generated bump pair. */
export type TextureBumpGloss =
  /** Alpha of the height map, as in the SDK's bump source. */
  | { kind: "heightAlpha" }
  /** One level for the whole surface, from 0 to 1. */
  | { kind: "constant"; level: number | null }
  /** Path of a gloss mask, averaged across its colour channels. */
  | { kind: "mask"; path: string };

/** References of a bump pair, which the tree folds under the texture declaring it. */
export type TextureBumpPair = {
  bump: string;
  companion: string;
};

/** Textures of a root set, one entry per reference, in reference order. */
export type TextureCatalog = {
  /** Addressing of the rows: by engine reference or by file path. */
  mode: TextureCatalogMode;
  /** Roots the catalog was listed from; later reads search the same ones. */
  roots: XrayRoots;
  /** `textures.ltx` of the roots, if any. Its declarations are not read. */
  texturesLtx: XrayAsset | null;
  entries: Array<TextureEntry>;
  /** Count of `.dds` files outside `textures\`, which have no engine reference and are not listed. */
  outsideTexturesCount: number;
  /** Count of loose files whose path is not Unicode, which are not listed. */
  unnamedCount: number;
};

/** Addressing of a texture catalog's rows. */
export enum ETextureCatalogMode {
  /** Game tree, archives included, listed by engine reference. Files outside `textures\` are only counted. */
  ROOTS = "roots",
  /** Plain directory, each texture and descriptor under it addressed by file path. */
  LOOSE_DIRECTORY = "looseDirectory",
}

/** Every `ETextureCatalogMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureCatalogMode = `${ETextureCatalogMode}`;

/**
 * Content of a texture file: the pixels of one reading, as stored or encoded again in a format.
 *
 * It describes a state, not an operation, so the page can compare it with the file and undo can restore it.
 */
export type TextureContent = {
  /** Stamp of the file when the pixels were read, or `None` for a texture without its own file. */
  read: FileStamp | null;
  /** Format the pixels are encoded in again, or `None` for the pixels as stored. */
  format: TextureEncodingFormat | null;
};

/** New content of the texture in a save, taken from its open document. */
export type TextureContentSave = {
  /** Open document holding the pixels and encodes. */
  documentId: SessionId;
  content: TextureContent;
  /** Stamp the editor read on the texture, or `None` when there was no file. */
  expected: FileStamp | null;
};

/** Everything the inspection panels show about one texture. */
export type TextureDescription = {
  source: TextureSource;
  /** Display name: the engine reference, or a standalone file's stem. */
  reference: string;
  /** Roots the description was resolved in; later reads search the same ones. */
  roots: XrayRoots;
  /** Resolved `.dds`, or `None` for a descriptor without a texture. */
  texture: XrayAsset | null;
  /**
   * Source of the texture's pixels: an asset of `roots`, or the path of a standalone file, which is never mounted.
   * `None` for a descriptor without a texture.
   */
  textureSource: AssetSource | null;
  /** Properties of the base texture file, when its bytes can be read. */
  base: AssetTextureDescriptor | null;
  /** Material the renderer builds for this texture, or `None` for a file outside every tree. */
  material: XrayMaterialDescriptor | null;
  /** Properties of the bound bump file, when the material binds one and its bytes can be read. */
  bump: AssetTextureDescriptor | null;
  /** Properties of the bound bump companion file, under the same conditions. */
  companion: AssetTextureDescriptor | null;
  /** Whether a `.thm` was found and parsed; otherwise the editor creates one. */
  hasDescriptor: boolean;
  /** Editable fields of the descriptor, or the SDK's defaults for a new one. */
  form: TextureDescriptorForm;
  /** Files an edit writes; absent for an archived texture. */
  targets: TextureEditTargets | null;
  /** Pair the bump generator writes for this texture, as descriptor references. */
  generatedBump: TextureBumpPair;
};

/** Descriptor fields the editor reads from a `.thm` and writes back. */
export type TextureDescriptorForm = {
  /** Texture type of the thumbnail, which `LoadTHM` checks before reading anything else. */
  textureType: number;
  bumpMode: number;
  /** Bump texture path without extension, with backslashes; empty when unused. */
  bumpName: string;
  /** Detail texture path in the same form. */
  detailName: string;
  detailScale: number | null;
  /** Whole `STextureParams` flag word, unnamed bits included. */
  flags: number;
  format: number;
  mipFilter: number;
  borderColor: number;
  fadeColor: number;
  fadeAmount: number;
  /** Mip level the converter starts fading from. */
  fadeDelay: number;
  material: number;
  materialWeight: number | null;
  extNormalMapName: string;
  /** Virtual height, read by the bump generator and never at runtime. */
  virtualHeight: number | null;
  /** Texture size the descriptor claims; the DDS holds the real one. */
  width: number;
  height: number;
};

/** Descriptor part of a save, always written. */
export type TextureDescriptorSave = {
  target: TextureSaveTarget;
  form: TextureDescriptorForm;
};

/** Session id of an opened texture document. */
export type TextureDocumentOpened = {
  sessionId: SessionId;
};

/** Files an edit of one texture writes, with the stamps the editor read. */
export type TextureEditTargets = {
  /** `.thm` to write, which may not exist yet. */
  descriptor: TextureSaveTarget;
  /** `.dds` to replace when its content changes. */
  texture: TextureSaveTarget;
};

/** Comparison of every candidate format with one reading of a document's texture. */
export type TextureEncodingComparison = {
  /** Document holding the encodes, which a save names. */
  documentId: SessionId;
  /** Display name of the texture. */
  reference: string;
  /** Stamp of the compared reading, or `None` for a texture without its own file. */
  read: FileStamp | null;
  /** Whether the document keeps the original pixels, so a later save can write them back. */
  isKept: boolean;
  /** Whether every candidate was encoded, or the run was cancelled. */
  outcome: JobOutcome;
  current: TextureEncodingCurrent;
  /** Encoded candidates, in the order of `DdsEncodeCandidate::ALL`. */
  candidates: Array<TextureEncodingReport>;
};

/** Properties of the original texture, for the row the candidates are compared with. */
export type TextureEncodingCurrent = {
  /** Format name from the file's header, which may be none of the five candidates. */
  label: string;
  fileBytes: number;
  gpuBytes: number;
  width: number;
  height: number;
  mipmapLevels: number;
};

/** Size and quality loss of one candidate format, measured against the original texture. */
export type TextureEncodingReport = {
  format: TextureEncodingFormat;
  /** Format name with the SDK's DXT name. */
  label: string;
  /** File size in bytes, header included. */
  fileBytes: number;
  /** Size in GPU memory in bytes: the whole mip chain without the header. */
  gpuBytes: number;
  encodeDuration: number;
  /** Peak signal-to-noise ratio in decibels, absent when nothing was lost. */
  psnr: number | null;
  /** Root mean square error per channel, in eight-bit units. */
  channelRmse: [number | null, number | null, number | null, number | null];
  /** Support of the format across the renderers, as a sentence for a badge. */
  supportSummary: string;
  compatibility: Array<TextureRendererSupport>;
  /** Whether the encode is still held and can be saved; the content store may have released it within its budget. */
  isKept: boolean;
};

/** Texture name and its files in the roots. */
export type TextureEntry = {
  /** Row label: an engine reference such as `ston\ston_beton05`, or a loose file's path below its root. */
  reference: string;
  /** Address that opens this row, accepted by the describe and write commands. */
  source: TextureSource;
  role: TextureRole;
  /** Winning `.dds` of the reference. */
  texture: XrayAsset | null;
  /** Winning `.thm` of the reference. */
  descriptor: XrayAsset | null;
};

/** Named bit of the `STextureParams` flag word. */
export type TextureFlagEntry = {
  /** Bit as a mask, not an index: the SDK's bits are not contiguous. */
  bit: number;
  label: string;
};

/** Support of a format in one renderer. */
export enum ETextureFormatSupport {
  SUPPORTED = "supported",
  UNSUPPORTED = "unsupported",
  /** Renderer code path not checked yet, not a refusal. */
  UNVERIFIED = "unverified",
}

/** Every `ETextureFormatSupport` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureFormatSupport = `${ETextureFormatSupport}`;

/** Result of a bump pair generation. */
export type TextureMakeBumpOutcome = {
  /** Whether the pair was written or the run was cancelled. */
  outcome: JobOutcome;
  /** Path of `<bump>.dds`, holding the normals and gloss. */
  bump: string;
  /** Path of `<bump>#.dds`, holding the compression error and height. */
  companion: string;
  /** Mean gloss of the surface, in `0..=1`. */
  glossPower: number | null;
  /** Whether the gloss is too low for a visible specular response. */
  isGlossTooDark: boolean;
};

/** Badges and bump pair of one descriptor, for the texture tree. */
export type TextureMaterialSummary = {
  /** Reference of the described texture. */
  reference: string;
  /** Pair the engine tries to bind, when it reads the declaration. */
  bump: TextureBumpPair | null;
  badges: TextureBadges;
};

/** Descriptor field that names another texture. */
export enum ETextureReferenceField {
  /** `bump_name`, the bump pair the engine binds. */
  BUMP = "bump",
  /** `detail_name`, the texture tiled over this one up close. */
  DETAIL = "detail",
}

/** Every `ETextureReferenceField` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureReferenceField = `${ETextureReferenceField}`;

/** Change of a descriptor field from one of the original's files to the copy's. */
export type TextureReferenceRename = {
  field: TextureReferenceField;
  /** Field value naming the original's file. */
  from: string;
  /** Field value naming the copy's file. */
  to: string;
};

/** Support of a format in a named renderer. */
export type TextureRendererSupport = {
  renderer: string;
  support: TextureFormatSupport;
};

/** Role of a texture by its name alone, without reading a descriptor. */
export enum ETextureRole {
  /** Texture a mesh or a level binds by name. */
  TEXTURE = "texture",
  /** First half of a bump pair: packed normal and gloss. */
  BUMP = "bump",
  /** Second half of a bump pair: packed error and height. */
  BUMP_COMPANION = "bumpCompanion",
}

/** Every `ETextureRole` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureRole = `${ETextureRole}`;

/** Treatment of the original's bump map in a Save as. */
export enum ETextureSaveAsBump {
  /** Copy the bump map files under the new name and point the copy's descriptor at them. */
  OWN = "own",
  /** Copy no bump map files; the copy keeps using the original's. */
  SHARED = "shared",
}

/** Every `ETextureSaveAsBump` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureSaveAsBump = `${ETextureSaveAsBump}`;

/** File of a copy, and the original's file it is made from. */
export type TextureSaveAsFile = {
  role: TextureSaveAsRole;
  /** Logical path of the original's file; `None` for a descriptor the original lacks, which is created. */
  from: string | null;
  /** Logical path of the copy's file. */
  to: string;
  /** Whether a file with this name already exists. It is replaced only when the save is forced. */
  isReplacing: boolean;
};

/** Result of a Save as. */
export type TextureSaveAsOutcome = {
  /** Whether the copy was written, or the run was cancelled with nothing written. */
  outcome: JobOutcome;
  /** Texture name of the copy. */
  reference: string;
  /** Paths of the files written on disk, in write order. */
  written: Array<string>;
};

/**
 * Files a Save as writes, and the descriptor fields it renames.
 *
 * The dialog and the save both build this plan, so the user confirms exactly what is written.
 */
export type TextureSaveAsPlan = {
  /** Normalized texture name of the copy. */
  destination: string;
  /** Whether the original has its own bump map files, so the bump choice matters. */
  hasBumpPair: boolean;
  /** Files to write, in write order: the texture and descriptor always, the bump map files only when copied. */
  files: Array<TextureSaveAsFile>;
  /** Descriptor fields changed to name the copy's files; empty when the bump map is shared. */
  renames: Array<TextureReferenceRename>;
};

/** Role of one file in a copied texture. */
export enum ETextureSaveAsRole {
  /** `.dds` with the pixels. */
  TEXTURE = "texture",
  /** `.thm` descriptor, written as edited. */
  DESCRIPTOR = "descriptor",
  /** `_bump.dds` from the bump generator. */
  BUMP = "bump",
  /** `_bump#.dds` beside the bump. */
  COMPANION = "companion",
  /** `.thm` of the bump, read by an SDK rebuild of the pair. */
  BUMP_DESCRIPTOR = "bumpDescriptor",
}

/** Every `ETextureSaveAsRole` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureSaveAsRole = `${ETextureSaveAsRole}`;

/** Texture a Save as copies, and the name of the copy. */
export type TextureSaveAsTarget = {
  /** Roots the texture was opened from, which the copy is written into. */
  roots: XrayRoots;
  /** Texture name of the original, such as `ston\ston_beton05`. */
  reference: string;
  /** Texture name of the copy in the same form, never a path on disk. */
  destination: string;
};

/** Result of a texture save. */
export type TextureSaveOutcome = {
  /** Whether the files were written, or the run was cancelled with nothing written. */
  outcome: JobOutcome;
  /** Paths of the files written. */
  written: Array<string>;
};

/** File to write, with the stamp the editor read. */
export type TextureSaveTarget = {
  /** Absolute path of the file to replace or create. */
  path: string;
  /** Stamp the editor read, or `None` for a new file. */
  expected: FileStamp | null;
};

/** Every `kind` the `TextureSource` union is told apart by, so a switch or a comparison names one. */
export enum ETextureSource {
  /** Loose `.dds` or `.thm` on disk, by its filesystem path. */
  FILE = "file",
  /** Texture of the roots, loose or archived, by its engine reference such as `ston\ston_beton05`. */
  ASSET = "asset",
}

/** Address of a texture. */
export type TextureSource =
  /** Loose `.dds` or `.thm` on disk, by its filesystem path. */
  | { kind: "file"; path: string }
  /** Texture of the roots, loose or archived, by its engine reference such as `ston\ston_beton05`. */
  | { kind: "asset"; reference: string };

/** Use of a texture's alpha, after the engine's three kinds of shader. */
export enum ETextureSurfaceAlpha {
  /** Alpha not read, as in the plain deferred base shader. */
  IGNORED = "ignored",
  /** Alpha clipped against `def_aref`, as in every `_aref` shader. */
  CUT_OUT = "cutOut",
  /** Alpha blended over the background, which the deferred pass never does. */
  BLENDED = "blended",
}

/** Every `ETextureSurfaceAlpha` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureSurfaceAlpha = `${ETextureSurfaceAlpha}`;

/** Body that shows a texture. */
export enum ETextureSurfaceShape {
  /** Flat body facing the camera, for judging the picture and its tiling. */
  PLANE = "plane",
  /** Curved body, whose grazing angles show a wrong tangent sign. */
  SPHERE = "sphere",
  /** Body with edges, which shows seams and the wrap of a tiling texture. */
  CUBE = "cube",
}

/** Every `ETextureSurfaceShape` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureSurfaceShape = `${ETextureSurfaceShape}`;

/** Changes the SDK's editor makes when a descriptor gets a texture type (`STextureParams::OnTypeChange`). */
export type TextureTypeChange = {
  textureType: number;
  /** Bits cleared from the flag word before `set_flags` are set. */
  clearedFlags: number;
  setFlags: number;
  /** Format the type sets, or `None` to keep the descriptor's own. */
  format: number | null;
  /** Mip filter the type sets, or `None` to keep the descriptor's own. */
  mipFilter: number | null;
};

/** Named values of the descriptor form's numeric fields. */
export type TextureVocabulary = {
  /** Texture types, which `LoadTHM` checks before reading anything else. */
  textureTypes: Array<TextureVocabularyEntry>;
  formats: Array<TextureVocabularyEntry>;
  /** Fifteen mip filters: fourteen kernels and `Advanced`, the SDK's own chain. */
  mipFilters: Array<TextureVocabularyEntry>;
  materials: Array<TextureVocabularyEntry>;
  bumpModes: Array<TextureVocabularyEntry>;
  /** Twelve bits the SDK names, in bit order. A flag word may carry other, unnamed bits. */
  flags: Array<TextureFlagEntry>;
  /** Changes each texture type makes to the other fields, as in the SDK's editor. */
  typeChanges: Array<TextureTypeChange>;
  /** Bump mode that makes the engine bind a pair. */
  bumpModeUse: number;
  /** Mean gloss below which a generated bump shows almost no specular response. */
  minimumGlossPower: number | null;
  /** Formats a bump pair can be generated in. A rebuild from the descriptor always writes DXT5. */
  bumpFormats: Array<TextureBumpFormatEntry>;
};

/** Value of a descriptor field with its SDK name. */
export type TextureVocabularyEntry = {
  /** Number stored in the file. */
  value: number;
  /** SDK identifier of the value. */
  label: string;
};

/** Request to rebuild a texture from an image. */
export type TexturesBuildRequest = {
  /** Path of the `.dds` to write, beside the descriptor. */
  destination: string;
  /** Path of the image to encode. A bump descriptor reads the height from its colour and the gloss from its alpha. */
  source: string;
  /** Descriptor that configures the build, with the editor's unsaved edits. */
  descriptor: TextureDescriptorForm;
  /**
   * Path of the external normal map a bump descriptor names, with its own `.thm` beside it; absent for any other
   * descriptor.
   */
  normalMap: string | null;
  quality: TextureEncodingQuality;
};

/** Request to compare the candidate formats of a texture. */
export type TexturesCompareRequest = {
  /** Document of the texture, which keeps the results. */
  documentId: SessionId;
  /** Stamp of the reading to compare. The document must keep it, or the file must still match it. */
  read: FileStamp | null;
  /** SDK name of the mip filter kernel, or `None` to compare the base level alone. */
  mipFilter: string | null;
  quality: TextureEncodingQuality;
};

/** Request to generate a bump pair from a height map. */
export type TexturesMakeBumpRequest = {
  /** Path of the texture the pair belongs to, without the `_bump` suffix or an extension. */
  destination: string;
  /** Path of the height map, averaged across its colour channels. */
  height: string;
  gloss: TextureBumpGloss;
  /** Path of a normal map of the same size, used instead of deriving normals from the height. */
  normalMap: string | null;
  /** Descriptor's `bump_virtual_height`; the SDK's default when absent. */
  virtualHeight: number | null;
  /** SDK name of the mip filter kernel; a box filter when absent. */
  mipFilter: string | null;
  /** Format of both halves. The error plane is measured against it. */
  format: GenerateBumpFormat;
  quality: TextureEncodingQuality;
};

/** Request to open a document of a texture, addressed as in a describe. */
export type TexturesOpenDocumentRequest = {
  sessionId: SessionId;
  source: TextureSource;
  roots: XrayRoots;
};

/** Request for the plan of a Save as, without writing. */
export type TexturesPlanSaveAsRequest = {
  target: TextureSaveAsTarget;
  /** Edited descriptor, whose bump and detail names the plan checks. */
  form: TextureDescriptorForm;
  bump: TextureSaveAsBump;
};

/** Request to save an edited texture under a new name. */
export type TexturesSaveAsRequest = {
  target: TextureSaveAsTarget;
  /** Edited descriptor, written as the copy's descriptor. */
  form: TextureDescriptorForm;
  /** Files of the original as the editor read them; the copy is refused when either has changed since. */
  sources: TextureEditTargets;
  /** Changed content of the copy's texture, or `None` to copy the original's. */
  texture: TextureContentSave | null;
  bump: TextureSaveAsBump;
  /** Whether to replace existing files with the copy's names. */
  isForced: boolean;
};

/**
 * Request to save a texture's descriptor and, when its content changed, the texture.
 *
 * Both are written together, so a texture is never left beside a descriptor naming its old format.
 */
export type TexturesSaveRequest = {
  descriptor: TextureDescriptorSave;
  texture: TextureContentSave | null;
};

/** Request to show a texture on a body. */
export type TexturesShowRequest = {
  source: TextureSource;
  /** Roots the texture is resolved in. */
  roots: XrayRoots;
  shape: TextureSurfaceShape;
  /** Number of times the texture repeats across the body, to reveal tiling seams. */
  tiling: number | null;
  alpha: TextureSurfaceAlpha;
  /** Width of the texture divided by its height, applied to the plane. */
  aspect: number | null;
};
