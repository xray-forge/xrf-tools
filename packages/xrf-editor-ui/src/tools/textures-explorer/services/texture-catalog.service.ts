import { inject, Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult } from "@wirestate/mobx";
import { TFlow } from "@xrf/flow";
import { toEnumMember } from "@xrf/ipc";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import {
  ETextureCatalogMode,
  TextureCatalog,
  TextureMaterialSummary,
  TextureSource,
} from "@xrf/ipc/types/xrf-editor-textures";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { createRoots, describeRoots } from "@/core/assets/lib/roots";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { ISessionRootOpening, SessionRootResource } from "@/core/session/lib/session-root-resource";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { buildTextureNodes, ITextureNode } from "@/tools/textures-explorer/lib/texture-catalog";

/**
 * Browses a set of roots, lists their textures and reads what each descriptor declares.
 */
@Injectable()
export class TextureCatalogService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Listing of the browsed roots, empty when nothing is open. */
  public readonly catalog: SessionRootResource<TextureCatalog> = new SessionRootResource(this.log, {
    subject: "texture catalog",
    close: texturesCommands.closeBrowse,
    restore: texturesCommands.restoreBrowse,
    adopted: (snapshot: SessionSnapshot<TextureCatalog>) => this.sweep(snapshot.value),
  });

  /** Summary of each descriptor in the roots, empty until they are read after the listing. */
  public readonly summaries: CommandOperation<Array<TextureMaterialSummary>> = new CommandOperation(this.log);

  public constructor(private readonly selectionService: TextureSelectionService = inject(TextureSelectionService)) {}

  /**
   * Whether any roots are browsed, which shows the tree panel.
   */
  @Computed()
  public get isBrowsing(): boolean {
    return this.catalog.value !== null;
  }

  /**
   * Browsed roots as the backend reported them, or null when none are open.
   */
  @Computed()
  public get roots(): Nullable<XrayRoots> {
    return this.catalog.value?.roots ?? null;
  }

  /**
   * Textures of the roots, each with its declared bump pair folded in.
   */
  @Computed()
  public get nodes(): Array<ITextureNode> {
    return buildTextureNodes(this.catalog.value?.entries ?? [], this.summaries.value ?? []);
  }

  /**
   * Restores the roots the backend is still browsing.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.catalog.restore());
  }

  /**
   * Browses a root and lists every texture the engine would find in it.
   *
   * @param root - Filesystem path of the directory or installation.
   * @param assetRoot - Extra tree listed and searched after it, or null for none.
   */
  @BoundAction()
  public async openRoot(root: string, assetRoot: Nullable<string> = null): Promise<void> {
    // The extra tree is listed too, so a mod's partial tree is merged with the full one, one row per engine reference.
    await this.open(TextureCatalogService.toOpening(createRoots([root, assetRoot]), ETextureCatalogMode.ROOTS));
  }

  /**
   * Lists a plain directory of textures, named by path instead of engine reference.
   *
   * @param directory - Filesystem path of the directory.
   */
  @BoundAction()
  public async openLooseDirectory(directory: string): Promise<void> {
    await this.open(TextureCatalogService.toOpening(createRoots([directory]), ETextureCatalogMode.LOOSE_DIRECTORY));
  }

  /**
   * Stops browsing and drops the selected texture.
   */
  @BoundAction()
  public async close(): Promise<void> {
    if (await flowResult(this.catalog.close())) {
      this.summaries.reset();
      this.selectionService.clear();
    }
  }

  /**
   * Opens a texture of the browsed roots.
   *
   * @param source - Source of the texture, as its row holds it.
   */
  public select(source: TextureSource): Promise<void> {
    const roots: Nullable<XrayRoots> = this.roots;

    if (!roots) {
      this.log.info("Cannot inspect a texture with nothing open:", source);

      return Promise.resolve();
    }

    return flowResult(this.selectionService.open(source, roots));
  }

  /**
   * Creates the request that opens and lists a set of roots.
   *
   * @param roots - Roots to list.
   * @param mode - Naming of the listed textures, by engine reference or by path.
   */
  private static toOpening(roots: XrayRoots, mode: ETextureCatalogMode): ISessionRootOpening<TextureCatalog> {
    return {
      label: describeRoots(roots),
      command: (sessionId: SessionId) => texturesCommands.openBrowse(sessionId, roots, mode),
    };
  }

  private async open(opening: ISessionRootOpening<TextureCatalog>): Promise<void> {
    await flowResult(this.catalog.open(opening.label, opening.command));
  }

  /**
   * Reads every descriptor of a listing, which gives the rows their badges. It runs after the tree is shown.
   *
   * @param catalog - Listing whose roots are read.
   */
  private *sweep(catalog: TextureCatalog): TFlow {
    this.summaries.reset();

    // Descriptors are read by engine reference, and a loose listing has none.
    if (toEnumMember(ETextureCatalogMode, catalog.mode) !== ETextureCatalogMode.ROOTS) {
      return;
    }

    yield* this.summaries.run({
      name: "Read texture descriptors",
      subject: describeRoots(catalog.roots),
      command: () => texturesCommands.describeCatalog(catalog.roots),
      failure: "Could not read the texture descriptors",
    });
  }
}
