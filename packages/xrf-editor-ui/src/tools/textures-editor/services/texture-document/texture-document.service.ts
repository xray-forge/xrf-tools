import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { Session, SessionScopeService } from "@xrf/ipc/session";
import { FileStamp } from "@xrf/ipc/types/xrf-editor-core";
import {
  TextureContent,
  TextureContentSave,
  TextureDescription,
  TextureDescriptorForm,
  TextureDocumentOpened,
  TextureEditTargets,
} from "@xrf/ipc/types/xrf-editor-textures";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { EditedDocument, IEditedPart } from "@/core/editing";
import { getTextureIdentity } from "@/core/textures/lib/texture-identity";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { toEditableForm } from "@/tools/textures-editor/lib/texture-descriptor-form";

/**
 * Open texture as its files hold it.
 */
export interface ITextureSource {
  /** Texture as last described, with the file stamps that guard a save. */
  description: TextureDescription;
  /** Fields of its descriptor, or the SDK's defaults when it has none. */
  form: TextureDescriptorForm;
  /** Content of its texture file: the pixels as read, or as this document last saved them. */
  texture: TextureContent;
}

/**
 * Editable part of the texture file, with its content as the only key.
 */
export interface ITextureFile {
  content: TextureContent;
}

/**
 * Contents the texture file can still get through an undo, a redo or a save, with the backend document that keeps them.
 */
interface ITextureReached {
  documentId: SessionId;
  contents: Array<TextureContent>;
}

/**
 * Holds the open texture as an edited document: the descriptor's fields and the content of the texture file.
 *
 * It follows the selected texture. Another texture opens another document, and the same one described again updates the
 * file state under the edits.
 *
 * The backend keeps the pixels of each reading while a step can still restore them, so an undo past a save that
 * re-encoded the texture writes back the original pixels.
 */
@Injectable()
export class TextureDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly document: EditedDocument<ITextureSource> = new EditedDocument(this.log);

  /** Fields of the descriptor. */
  public readonly fields: IEditedPart<TextureDescriptorForm> = this.document.part<TextureDescriptorForm>({
    read: <K extends keyof TextureDescriptorForm>(source: ITextureSource, key: K) => source.form[key],
  });

  /**
   * Content of the texture file.
   *
   * An edit applies to the pixels of one reading, so it is dropped when the file changes on disk.
   */
  public readonly texture: IEditedPart<ITextureFile> = this.document.part<ITextureFile>({
    read: (source: ITextureSource) => source.texture,
    isCurrent: (content: TextureContent, source: ITextureSource) =>
      comparer.structural(content.read, source.texture.read),
  });

  /** Id of the backend's document of the open texture, used by a comparison and a save. */
  @Observable()
  public held: AsyncState<SessionId> = AsyncState.idle();

  private readonly opening: Session = new Session(texturesCommands.closeDocument, inject(SessionScopeService));

  private followed: Array<() => void> = [];

  public constructor(private readonly selectionService: TextureSelectionService = inject(TextureSelectionService)) {}

  /**
   * Fields of the descriptor as edited, or null when nothing is open.
   */
  @Computed()
  public get form(): Nullable<TextureDescriptorForm> {
    const source: Nullable<ITextureSource> = this.document.source;

    if (!source) {
      return null;
    }

    const form: Partial<TextureDescriptorForm> = {};

    for (const key of Object.keys(source.form) as Array<keyof TextureDescriptorForm>) {
      Object.assign(form, { [key]: this.fields.get(key) });
    }

    return form as TextureDescriptorForm;
  }

  /**
   * Content of the texture file as edited, or null when nothing is open.
   */
  @Computed()
  public get content(): Nullable<TextureContent> {
    return this.document.source ? this.texture.get("content") : null;
  }

  /**
   * Contents the texture file can still get: the one on disk, the edited one and those of the undo and redo steps.
   */
  @Computed()
  private get reached(): Nullable<ITextureReached> {
    const documentId: Nullable<SessionId> = this.held.value;
    const source: Nullable<ITextureSource> = this.document.source;

    return documentId && source
      ? { documentId, contents: [source.texture, ...this.texture.getReached("content")] }
      : null;
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.selectionService.selected.value, this.follow, { fireImmediately: true }),
      reaction(() => this.reached, this.retain, { equals: comparer.structural }),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
    this.close();
  }

  /**
   * Returns the texture content for a save to write.
   *
   * @param targets - Files the texture was read from.
   * @returns The content, or null when it is unchanged or the backend holds no document of the texture.
   */
  public toContentSave(targets: TextureEditTargets): Nullable<TextureContentSave> {
    const documentId: Nullable<SessionId> = this.held.value;
    const content: Nullable<TextureContent> = this.content;

    if (!documentId || !content || !this.texture.isEdited("content")) {
      return null;
    }

    return { content, documentId, expected: targets.texture.expected };
  }

  /**
   * Creates the file state of a described texture.
   *
   * @param description - Texture as the backend resolved it.
   * @param texture - Content of its texture file.
   */
  public toSource(description: TextureDescription, texture: TextureContent): ITextureSource {
    return { description, form: toEditableForm(description), texture };
  }

  /**
   * Follows the selected texture. Another texture opens a new document, and the same one described again updates the
   * file state.
   *
   * The known content is kept while the file's stamp is unchanged; otherwise the content is a new reading.
   */
  @BoundAction()
  private follow(description: Nullable<TextureDescription>): void {
    const source: Nullable<ITextureSource> = this.document.source;

    if (!description) {
      this.close();
    } else if (!source || getTextureIdentity(source.description) !== getTextureIdentity(description)) {
      this.document.open(this.toSource(description, { format: null, read: this.getStamp(description) }));
      this.hold(description);
    } else {
      const read: Nullable<FileStamp> = this.getStamp(description);
      const isKnown: boolean = comparer.structural(read, this.getStamp(source.description));

      this.document.rebase(this.toSource(description, isKnown ? source.texture : { format: null, read }));
    }
  }

  /**
   * Opens the backend's document of a texture, closing the previous one.
   */
  @LatestFlow("held")
  private *hold(description: TextureDescription): TFlow {
    this.held = AsyncState.loading();

    try {
      const opened: TextureDocumentOpened = yield* call(
        this.opening.open((sessionId: SessionId) =>
          texturesCommands.openDocument({ roots: description.roots, sessionId, source: description.source })
        )
      );

      this.held = this.held.asReady(opened.sessionId);
    } catch (error: unknown) {
      this.log.error("Failed to open the texture's document:", description.reference, error);

      this.held = this.held.asFailed(transformError(error), null);
    }
  }

  /**
   * Tells the backend which contents to keep, so it frees the pixels that no step can restore.
   */
  @LatestFlow()
  private *retain(reached: Nullable<ITextureReached>): TFlow {
    if (!reached) {
      return;
    }

    try {
      yield* call(texturesCommands.retainContents(reached.documentId, reached.contents));
    } catch (error: unknown) {
      this.log.error("Failed to let the texture's unreached pixels go:", error);
    }
  }

  @BoundAction()
  private close(): void {
    cancelFlow(this, "held");

    this.document.close();
    this.opening.release();
    this.held = AsyncState.idle();
  }

  /**
   * Returns the stamp of the texture file, or null when the texture has no file on disk.
   *
   * @param description - Texture as the backend resolved it.
   */
  private getStamp(description: TextureDescription): Nullable<FileStamp> {
    return description.targets?.texture.expected ?? null;
  }
}
