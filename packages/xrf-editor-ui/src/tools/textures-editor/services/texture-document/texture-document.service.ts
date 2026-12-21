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

/** What the files say of the open texture. */
export interface ITextureSource {
  /** The texture as last described, whose targets carry the stamps a save is guarded by. */
  description: TextureDescription;
  /** Its descriptor's fields, or the SDK's new descriptor where it has none. */
  form: TextureDescriptorForm;
  /** What its texture file holds: the pixels a reading found, or what a save of this document wrote of them. */
  texture: TextureContent;
}

/** What the texture file holds, the one key of the texture part. */
export interface ITextureFile {
  content: TextureContent;
}

/** The contents of the texture file the open document can still come to hold, by the backend's document of it. */
interface ITextureReached {
  documentId: SessionId;
  contents: Array<TextureContent>;
}

/**
 * What the files say of the open texture and the edits over it: its descriptor's fields, and what its texture file
 * holds. The document follows the texture on screen: another texture is another document, and the same one described
 * again is what the files say now. The backend keeps the pixels each reading of the file was weighed from while a step
 * can still put them back, so an undo past a save that re-encoded writes the pixels it replaced; it is told once a
 * step no longer can. It knows nothing of how it is saved or shown.
 */
@Injectable()
export class TextureDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly document: EditedDocument<ITextureSource> = new EditedDocument(this.log);

  /** The descriptor's fields by name. */
  public readonly fields: IEditedPart<TextureDescriptorForm> = this.document.part<TextureDescriptorForm>({
    read: <K extends keyof TextureDescriptorForm>(source: ITextureSource, key: K) => source.form[key],
  });

  /**
   * What the texture file holds. A change is of the pixels one reading found, so once the file changed on disk it is
   * let go rather than written over what changed it.
   */
  public readonly texture: IEditedPart<ITextureFile> = this.document.part<ITextureFile>({
    read: (source: ITextureSource) => source.texture,
    isCurrent: (content: TextureContent, source: ITextureSource) =>
      comparer.structural(content.read, source.texture.read),
  });

  /** The backend's document of the open texture, by the id a weighing and a save name it by. */
  @Observable()
  public held: AsyncState<SessionId> = AsyncState.idle();

  private readonly opening: Session = new Session(texturesCommands.closeDocument, inject(SessionScopeService));

  private followed: Array<() => void> = [];

  public constructor(private readonly selectionService: TextureSelectionService = inject(TextureSelectionService)) {}

  /** The descriptor's fields as edited, or null while nothing is open. */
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

  /** What the texture file is to hold, or null while nothing is open. */
  @Computed()
  public get content(): Nullable<TextureContent> {
    return this.document.source ? this.texture.get("content") : null;
  }

  /** What the texture file can still come to hold: as the files say, as edited, or as a step puts it back. */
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
   * @param targets - The files the texture was read from.
   * @returns What a write makes the texture hold, from what the backend's document keeps; null where that is unchanged
   * or the backend holds no document of it.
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
   * @param description - The texture as described.
   * @param texture - What its file holds.
   * @returns What the files say once it is.
   */
  public toSource(description: TextureDescription, texture: TextureContent): ITextureSource {
    return { description, form: toEditableForm(description), texture };
  }

  /**
   * Follows the texture on screen: another texture opens another document, the same one described again is what the
   * files say now. Its file holds what this document knew while its stamp is the one known, and the pixels of a new
   * reading otherwise.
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

  /** Opens the backend's document of a texture, closing the one of the texture before. */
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

  /** Lets the backend's document go of the pixels kept for readings nothing reaches any more. */
  @LatestFlow("retain")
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
   * @param description - A described texture.
   * @returns The stamp its file carries, or null for one with no file of its own.
   */
  private getStamp(description: TextureDescription): Nullable<FileStamp> {
    return description.targets?.texture.expected ?? null;
  }
}
