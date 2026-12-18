import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import {
  ETextureSource,
  TextureBadges,
  TextureCatalog,
  TextureDescription,
  TextureDescriptorForm,
  TextureEncodingComparison,
  TextureEntry,
  TextureMaterialSummary,
  TextureRole,
  TextureVocabulary,
} from "@xrf/ipc/types/xrf-editor-textures";
import { XrayMaterialDescriptor } from "@xrf/ipc/types/xrf-material";
import { EGenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";
import { EXrayMountMode, XrayAsset, XrayRoots } from "@xrf/ipc/types/xrf-vfs";

/** The engine reference of a texture, its bump, and that bump's companion, which most cases need together. */
export const MOCK_TEXTURE: string = "ston\\ston_beton05";
export const MOCK_BUMP: string = "ston\\ston_beton05_bump";
export const MOCK_COMPANION: string = "ston\\ston_beton05_bump#";
/** The backend document a texture's comparisons and saves name. */
export const MOCK_TEXTURE_DOCUMENT_ID: string = "f57e0fd0-9098-4bb1-8e7f-d29733d9f68e";

/** A loose file of the browsed tree. */
export function mockTextureAsset(logicalPath: string, root: string = "C:\\gamedata"): XrayAsset {
  return { container: { kind: "directory", relativePath: logicalPath, root }, logicalPath };
}

/** An entry served out of an archive volume rather than a loose tree. */
export function mockArchivedTextureAsset(logicalPath: string): XrayAsset {
  return { container: { kind: "archive", path: "C:\\game\\db\\textures.db0" }, logicalPath };
}

export function mockTextureBadges(overrides: Partial<TextureBadges> = {}): TextureBadges {
  return {
    isBumped: false,
    isDegraded: false,
    isDetailAssociated: false,
    isEngineSkipped: false,
    isUnreadable: false,
    ...overrides,
  };
}

/**
 * One row of the catalog listing.
 *
 * Both files by default, since a texture with neither would not be listed at all; a case wanting an orphan descriptor
 * or a bare file overrides one of them with `null`.
 */
export function mockTextureEntry(reference: string, overrides: Partial<TextureEntry> = {}): TextureEntry {
  return {
    descriptor: mockTextureAsset(`textures\\${reference}.thm`),
    reference,
    role: roleOf(reference),
    source: { kind: ETextureSource.ASSET, reference },
    texture: mockTextureAsset(`textures\\${reference}.dds`),
    ...overrides,
  };
}

/** What the sweep made of one descriptor. */
export function mockTextureSummary(
  reference: string,
  overrides: Partial<TextureMaterialSummary> = {}
): TextureMaterialSummary {
  return { badges: mockTextureBadges(), bump: null, reference, ...overrides };
}

/** A summary declaring a bump pair, which is what folds both halves under this texture. */
export function mockBumpedTextureSummary(
  reference: string = MOCK_TEXTURE,
  bump: string = MOCK_BUMP,
  companion: string = MOCK_COMPANION
): TextureMaterialSummary {
  return mockTextureSummary(reference, {
    badges: mockTextureBadges({ isBumped: true }),
    bump: { bump, companion },
  });
}

export function mockTextureRoots(root: string = "C:\\gamedata"): XrayRoots {
  return { asset: null, roots: [{ mode: EXrayMountMode.AUTO, path: root }] };
}

export function mockTextureCatalog(
  entries: Array<TextureEntry>,
  overrides: Partial<TextureCatalog> = {}
): TextureCatalog {
  return {
    entries,
    mode: "roots",
    outsideTexturesCount: 0,
    roots: mockTextureRoots(),
    texturesLtx: null,
    unnamedCount: 0,
    ...overrides,
  };
}

/** A material the engine reads nothing from, which is what most textures have. */
export function mockFlatMaterial(overrides: Partial<XrayMaterialDescriptor> = {}): XrayMaterialDescriptor {
  return {
    bump: null,
    declaration: { kind: "noDescriptor" },
    descriptor: null,
    material: 1,
    detail: null,
    outcome: "flat",
    ...overrides,
  };
}

/** A descriptor's editable fields, neutral where a case does not set them. */
export function mockTextureDescriptorForm(overrides: Partial<TextureDescriptorForm> = {}): TextureDescriptorForm {
  return {
    borderColor: 0,
    bumpMode: 0,
    bumpName: "",
    detailName: "",
    detailScale: 1,
    extNormalMapName: "",
    fadeAmount: 0,
    fadeColor: 0,
    fadeDelay: 0,
    flags: 0,
    format: 0,
    height: 0,
    material: 0,
    materialWeight: 0,
    mipFilter: 0,
    textureType: 0,
    virtualHeight: 0.05,
    width: 0,
    ...overrides,
  };
}

export function mockTextureDescription(
  reference: string = MOCK_TEXTURE,
  overrides: Partial<TextureDescription> = {}
): TextureDescription {
  return {
    base: { shape: null, size: 1024 },
    bump: null,
    companion: null,
    form: mockTextureDescriptorForm(),
    generatedBump: { bump: `${reference}_bump`, companion: `${reference}_bump#` },
    hasDescriptor: false,
    material: mockFlatMaterial(),
    reference,
    roots: mockTextureRoots(),
    source: { kind: ETextureSource.ASSET, reference },
    targets: null,
    texture: mockTextureAsset(`textures\\${reference}.dds`),
    textureSource: { kind: EAssetSource.ASSET, logicalPath: `textures\\${reference}.dds` },
    ...overrides,
  };
}

/** The role the backend reads off a name, mirrored here so a fixture does not have to state the obvious. */
function roleOf(reference: string): TextureRole {
  if (reference.endsWith("#")) {
    return "bumpCompanion";
  }

  return reference.endsWith("_bump") ? "bump" : "texture";
}

/**
 * The names the SDK gives a descriptor's numbers, as the backend answers them.
 *
 * Short rather than complete: a test asserting how a field is named needs one entry it can point at, and a full table
 * would make every one of them a place to remember when the format gains a value.
 *
 * @param overrides - Fields to replace.
 * @returns A vocabulary a form can render.
 */
export function mockTextureVocabulary(overrides: Partial<TextureVocabulary> = {}): TextureVocabulary {
  return {
    bumpModes: [
      { label: "None", value: 1 },
      { label: "Use", value: 2 },
    ],
    bumpFormats: [
      {
        format: EGenerateBumpFormat.BC3,
        isRefusedAnywhere: false,
        label: "BC3 (DXT5)",
        supportSummary: "all renderers, GL unverified",
      },
      {
        format: EGenerateBumpFormat.BC7,
        isRefusedAnywhere: true,
        label: "BC7",
        supportSummary: "not on DX9, GL unverified",
      },
    ],
    bumpModeUse: 2,
    minimumGlossPower: 0.1,
    flags: [
      { bit: 1, label: "flGenerateMipMaps" },
      { bit: 1 << 25, label: "flHasAlpha" },
    ],
    formats: [
      { label: "tfDXT1", value: 0 },
      { label: "tfDXT5", value: 4 },
    ],
    materials: [{ label: "mtOrenNayar_Blin", value: 0 }],
    mipFilters: [{ label: "kMIPFilterBox", value: 1 }],
    textureTypes: [
      { label: "ttImage", value: 0 },
      { label: "ttTerrain", value: 4 },
    ],
    typeChanges: [
      { clearedFlags: 0, format: null, mipFilter: null, setFlags: 0, textureType: 0 },
      { clearedFlags: 1, format: 0, mipFilter: null, setFlags: 1 << 24, textureType: 4 },
    ],
    ...overrides,
  };
}

/** A completed comparison of a described texture's reading, held by its document. */
export function mockTextureEncodingComparison(
  overrides: Partial<TextureEncodingComparison> = {}
): TextureEncodingComparison {
  const description: TextureDescription = mockTextureDescription();

  return {
    documentId: MOCK_TEXTURE_DOCUMENT_ID,
    reference: description.reference,
    read: description.targets?.texture.expected ?? null,
    isKept: true,
    outcome: "completed",
    current: { fileBytes: 2048, gpuBytes: 1024, height: 16, label: "DXT5", mipmapLevels: 1, width: 16 },
    candidates: (["bc1", "bc3"] as const).map((format) => ({
      format,
      label: format === "bc1" ? "BC1 (DXT1)" : "BC3 (DXT5)",
      channelRmse: [0, 0, 0, 0],
      compatibility: [],
      encodeDuration: 30,
      fileBytes: 1024,
      gpuBytes: 512,
      isKept: true,
      psnr: 42,
      supportSummary: "all renderers, GL unverified",
    })),
    ...overrides,
  };
}
