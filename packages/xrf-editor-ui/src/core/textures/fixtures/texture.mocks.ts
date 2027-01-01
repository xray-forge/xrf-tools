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
import { XrayMaterialDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { EGenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";
import { EXrayMountMode, XrayAsset, XrayRoots } from "@xrf/ipc/types/xrf-vfs";

/**
 * Engine references of a texture, its bump and the bump's companion.
 */
export const MOCK_TEXTURE: string = "ston\\ston_beton05";
export const MOCK_BUMP: string = "ston\\ston_beton05_bump";
export const MOCK_COMPANION: string = "ston\\ston_beton05_bump#";
/**
 * Id of the backend document that a texture's comparisons and saves name.
 */
export const MOCK_TEXTURE_DOCUMENT_ID: string = "f57e0fd0-9098-4bb1-8e7f-d29733d9f68e";

/**
 * Creates a loose file of the browsed tree.
 */
export function mockTextureAsset(logicalPath: string, root: string = "C:\\gamedata"): XrayAsset {
  return { container: { kind: "directory", relativePath: logicalPath, root }, logicalPath };
}

/**
 * Creates an entry served from an archive volume.
 */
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
 * Creates a row of the catalog listing, with both files unless one is overridden with `null`.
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

/**
 * Creates the summary of one descriptor.
 */
export function mockTextureSummary(
  reference: string,
  overrides: Partial<TextureMaterialSummary> = {}
): TextureMaterialSummary {
  return { badges: mockTextureBadges(), bump: null, reference, ...overrides };
}

/**
 * Creates a summary that declares a bump pair.
 */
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

/**
 * Creates a flat material, one without a descriptor or a bump.
 */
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

/**
 * Creates a descriptor's editable fields, neutral unless overridden.
 */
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

/**
 * Returns the role the backend reads off a name.
 */
function roleOf(reference: string): TextureRole {
  if (reference.endsWith("#")) {
    return "bumpCompanion";
  }

  return reference.endsWith("_bump") ? "bump" : "texture";
}

/**
 * Creates the SDK's names for a descriptor's numbers, with only a few entries of each kind.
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

/**
 * Creates a completed encoding comparison of a described texture, held by its document.
 */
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
