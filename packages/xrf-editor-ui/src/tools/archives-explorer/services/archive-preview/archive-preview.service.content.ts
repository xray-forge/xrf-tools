import { fetchBulk } from "@xrf/ipc";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { archivesBulkRoutes } from "@xrf/ipc/commands/archives-bulk";
import { SessionId } from "@xrf/ipc/types/xrf-session";

import { IArchiveEntry } from "@/core/archive/lib/entry";
import { TArchiveContent } from "@/core/archive/lib/selection";

/**
 * Reads files of the open subject as preview content.
 */
export class ArchiveContentReader {
  /**
   * Reads one file as the requested kind of content.
   *
   * @param sessionId - Session of the open subject.
   * @param entry - File to read.
   * @param kind - Kind of content to read.
   * @returns Content for the preview.
   */
  public read(sessionId: SessionId, entry: IArchiveEntry, kind: TArchiveContent["kind"]): Promise<TArchiveContent> {
    // Without a default case, a new kind fails to compile here.
    switch (kind) {
      case "audio":
        return this.readAudio(sessionId, entry);

      case "texture":
        return this.readTexture(sessionId, entry);

      case "image":
        return this.readImage(sessionId, entry);

      case "description":
        return this.readDescription(sessionId, entry);

      case "text":
        return this.readText(sessionId, entry);
    }
  }

  /**
   * Reads a file as Windows-1251 text.
   */
  private async readText(sessionId: SessionId, entry: IArchiveEntry): Promise<TArchiveContent> {
    return { kind: "text", result: (await archivesCommands.readFile(sessionId, entry.name)).value };
  }

  /**
   * Reads the description of a binary file, which can also say that the format has no describer yet.
   */
  private async readDescription(sessionId: SessionId, entry: IArchiveEntry): Promise<TArchiveContent> {
    return {
      description: (await archivesCommands.describeFile(sessionId, entry.name)).value,
      kind: "description",
    };
  }

  /**
   * Reads the engine parameters of a sound. The player opens the sound itself by the same session and name.
   */
  private async readAudio(sessionId: SessionId, entry: IArchiveEntry): Promise<TArchiveContent> {
    return {
      descriptor: (await archivesCommands.describeAudio(sessionId, entry.name)).value,
      kind: "audio",
      name: entry.name,
      sessionId,
    };
  }

  /**
   * Reads the shape of a texture and the PNG the backend decoded it into.
   */
  private async readTexture(sessionId: SessionId, entry: IArchiveEntry): Promise<TArchiveContent> {
    const [texture, bytes] = await Promise.all([
      archivesCommands.describeTexture(sessionId, entry.name),
      fetchBulk(archivesBulkRoutes.readTexture(sessionId, entry.name)),
    ]);

    return { bytes: new Uint8Array(bytes), descriptor: texture.value, kind: "texture" };
  }

  /**
   * Reads the shape and the stored bytes of a picture that the webview draws itself.
   */
  private async readImage(sessionId: SessionId, entry: IArchiveEntry): Promise<TArchiveContent> {
    const [image, bytes] = await Promise.all([
      archivesCommands.describeImage(sessionId, entry.name),
      fetchBulk(archivesBulkRoutes.readEntry(sessionId, entry.name)),
    ]);

    return { bytes: new Uint8Array(bytes), descriptor: image.value, kind: "image" };
  }
}
