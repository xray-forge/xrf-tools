import { Nullable } from "@xrf/types";

import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureCatalogService } from "@/tools/textures-explorer/services/texture-catalog.service";

/**
 * Kind of thing the form opens.
 */
export enum ETextureOpenMode {
  /** Game folder, mounted as the engine does it: its archives, with the gamedata tree searched before them. */
  GAME = "game",
  /** Gamedata tree, listed by engine reference. */
  DIRECTORY = "directory",
  /** Plain directory outside a game tree, listed by path. */
  LOOSE_DIRECTORY = "looseDirectory",
  /** Single texture with the descriptor beside it. */
  TEXTURE = "texture",
}

/**
 * Services and extra root that a mode opens its session with.
 */
export interface ITextureOpenSession {
  catalogService: TextureCatalogService;
  selectionService: TextureSelectionService;
  /**
   * Extra tree searched after the opened path, or null for none.
   */
  assetRoot: Nullable<string>;
}

/**
 * Way to open textures, with the texts of the form and the action it runs.
 */
export interface ITextureOpenModeDescriptor {
  id: ETextureOpenMode;
  /** Label of the mode in the toggle. */
  label: string;
  /** Text on what the mode reads. */
  description: string;
  submitLabel: string;
  /** Texts of the path field. */
  field: { label: string; description: string };
  /** Whether the form describes what the chosen path holds, which applies only to a root. */
  isRootProbed: boolean;
  /**
   * Starts a session of this mode in place of the previous one.
   *
   * Implementations await the flows they call, since a decorated flow is typed as a generator, not as a promise.
   */
  open: (path: string, session: ITextureOpenSession) => Promise<void>;
}

/**
 * Browses a root, as both root modes do.
 *
 * @param path - Directory to browse.
 * @param session - Services and extra root of the session.
 */
async function openRoots(path: string, session: ITextureOpenSession): Promise<void> {
  const { assetRoot, catalogService, selectionService } = session;

  selectionService.setAssetRoot(assetRoot);

  await catalogService.openRoot(path, assetRoot);
}

/**
 * Modes of the form in toggle order, from the widest to a single texture.
 */
export const TEXTURE_OPEN_MODES: ReadonlyArray<ITextureOpenModeDescriptor> = [
  {
    description:
      "Lists every texture the game mounts: its archive volumes, and the loose gamedata tree standing in front of " +
      "them. Files outside the textures directory are counted rather than listed. Nothing is written.",
    field: {
      description: "Folder holding fsgame.ltx (fsgame_<game>.ltx in an Enhanced Edition)",
      label: "Game folder",
    },
    id: ETextureOpenMode.GAME,
    isRootProbed: true,
    label: "Game",
    open: openRoots,
    submitLabel: "Browse",
  },
  {
    description:
      "Lists every texture under the root, archives included, and reads what each descriptor declares. Files " +
      "outside the textures directory are counted rather than listed. Nothing is written.",
    field: { description: "Gamedata tree, or the textures directory inside one", label: "Gamedata directory" },
    id: ETextureOpenMode.DIRECTORY,
    isRootProbed: true,
    label: "Gamedata",
    open: openRoots,
    submitLabel: "Browse",
  },
  {
    description:
      "Lists every dds under the folder by its own path, for textures that are not in a game tree and have no " +
      "engine reference. Descriptors are not swept, because there are no references to sweep them by. Nothing is " +
      "written.",
    field: { description: "Any directory holding dds files, in a game tree or not", label: "Textures directory" },
    id: ETextureOpenMode.LOOSE_DIRECTORY,
    isRootProbed: false,
    label: "Directory",
    open: async (path: string, { assetRoot, catalogService, selectionService }: ITextureOpenSession): Promise<void> => {
      selectionService.setAssetRoot(assetRoot);

      await catalogService.openLooseDirectory(path);
    },
    submitLabel: "Browse",
  },
  {
    description: "Reads one texture and the descriptor beside it. Nothing is written.",
    field: { description: "Dds texture, or the thm descriptor beside it", label: "Texture file" },
    id: ETextureOpenMode.TEXTURE,
    isRootProbed: false,
    label: "Texture",
    open: async (path: string, { assetRoot, catalogService, selectionService }: ITextureOpenSession): Promise<void> => {
      await catalogService.close();

      selectionService.setAssetRoot(assetRoot);

      await selectionService.openFile(path);
    },
    submitLabel: "Open",
  },
];

/**
 * Ids of the modes, used to reject a remembered mode that no longer exists.
 */
export const TEXTURE_OPEN_MODE_IDS: ReadonlyArray<ETextureOpenMode> = TEXTURE_OPEN_MODES.map(
  (it: ITextureOpenModeDescriptor) => it.id
);

/**
 * Returns the descriptor of a mode, or of the first one for an unknown id.
 *
 * @param id - Id of the mode.
 */
export function getTextureOpenMode(id: ETextureOpenMode): ITextureOpenModeDescriptor {
  return TEXTURE_OPEN_MODES.find((mode: ITextureOpenModeDescriptor) => mode.id === id) ?? TEXTURE_OPEN_MODES[0];
}
