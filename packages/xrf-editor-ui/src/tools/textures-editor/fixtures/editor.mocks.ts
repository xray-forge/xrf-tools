import { Binding, Container } from "@wirestate/core";
import { EAssetsBulkRoute } from "@xrf/ipc/commands/assets-bulk";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { ETexturesBulkRoute } from "@xrf/ipc/commands/textures-bulk";
import { IpcCommandMocks, mockIpcBulkRoutes, mockIpcCommands } from "@xrf/ipc/testing";
import { FileStamp } from "@xrf/ipc/types/xrf-editor-core";
import {
  TextureDescription,
  TextureDocumentOpened,
  TextureEncodingComparison,
  TextureSaveOutcome,
  TexturesSaveRequest,
} from "@xrf/ipc/types/xrf-editor-textures";

import {
  MOCK_TEXTURE,
  MOCK_TEXTURE_DOCUMENT_ID,
  mockTextureDescription,
  mockTextureEncodingComparison,
  mockTextureVocabulary,
} from "@/core/textures/fixtures/texture.mocks";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { mockContainer } from "@/fixtures/utils/container";
import { TEXTURES_EDITOR_TOOL } from "@/tools/textures-editor/tool";

/**
 * Stamp of the texture file when it is first read.
 */
export const MOCK_TEXTURE_STAMP: FileStamp = { modifiedMs: 1, size: 3 };

/**
 * Files of the mocked backend after the editor's writes.
 */
export interface IMockTextureFiles {
  /** Every save request, in order. */
  saves: Array<TexturesSaveRequest>;
  /** Current stamp of the texture file. */
  stamp: FileStamp;
}

/**
 * Creates a loose texture with writable files, whose stamp is {@link MOCK_TEXTURE_STAMP}.
 *
 * @param overrides - Fields to replace.
 */
export function mockWritableTexture(overrides: Partial<TextureDescription> = {}): TextureDescription {
  return mockTextureDescription(MOCK_TEXTURE, {
    targets: {
      descriptor: { expected: null, path: `C:\\gamedata\\textures\\${MOCK_TEXTURE}.thm` },
      texture: { expected: MOCK_TEXTURE_STAMP, path: `C:\\gamedata\\textures\\${MOCK_TEXTURE}.dds` },
    },
    ...overrides,
  });
}

/**
 * Mocks the backend commands of the editor over one texture. A save that writes the texture changes its stamp, and
 * describing the texture returns what was saved.
 *
 * @param description - Texture before any save.
 * @param responses - Responses to replace.
 * @returns The files, updated as they are written.
 */
export function mockTextureEditorCommands(
  description: TextureDescription,
  responses: IpcCommandMocks = {}
): IMockTextureFiles {
  const files: IMockTextureFiles = { saves: [], stamp: description.targets?.texture.expected ?? MOCK_TEXTURE_STAMP };

  function describe(): TextureDescription {
    const save: TexturesSaveRequest | undefined = files.saves.at(-1);

    return {
      ...description,
      form: save?.descriptor.form ?? description.form,
      hasDescriptor: description.hasDescriptor || save !== undefined,
      targets: description.targets && {
        ...description.targets,
        texture: { ...description.targets.texture, expected: files.stamp },
      },
    };
  }

  mockIpcCommands({
    [ETexturesCommand.DESCRIBE]: describe,
    [ETexturesCommand.GET_VOCABULARY]: mockTextureVocabulary(),
    [ETexturesCommand.OPEN_DOCUMENT]: (): TextureDocumentOpened => ({ sessionId: MOCK_TEXTURE_DOCUMENT_ID }),
    [ETexturesCommand.CLOSE_DOCUMENT]: undefined,
    [ETexturesCommand.RETAIN_CONTENTS]: undefined,
    [ETexturesCommand.COMPARE_ENCODINGS]: (): TextureEncodingComparison =>
      mockTextureEncodingComparison({ read: files.stamp }),
    [ETexturesCommand.SAVE]: (args?: Record<string, unknown>): TextureSaveOutcome => {
      const request: TexturesSaveRequest = args?.request as TexturesSaveRequest;

      files.saves.push(request);

      if (request.texture) {
        files.stamp = { modifiedMs: files.stamp.modifiedMs + 1, size: files.stamp.size };
      }

      return { outcome: "completed", written: [] };
    },
    ...responses,
  });

  mockIpcBulkRoutes({
    [EAssetsBulkRoute.READ_TEXTURE]: new ArrayBuffer(0),
    [ETexturesBulkRoute.READ_CONTENT]: new ArrayBuffer(8),
  });

  return files;
}

/**
 * Creates the editor's container with a texture open. It is not provisioned: rendering the workspace provisions it, and
 * a service test does so itself.
 *
 * @param description - Texture to open.
 * @param responses - Responses to replace.
 * @returns The container, with the files the editor writes.
 */
export async function mockTexturesEditor(
  description: TextureDescription = mockWritableTexture(),
  responses: IpcCommandMocks = {}
): Promise<{ container: Container; files: IMockTextureFiles }> {
  const files: IMockTextureFiles = mockTextureEditorCommands(description, responses);

  // The tool's own bindings are used, so a missing dependency fails here as it would in the app.
  const runtime = await TEXTURES_EDITOR_TOOL.load?.();
  const container: Container = mockContainer([...((runtime?.container?.bindings ?? []) as Array<Binding>)]);

  await container.get(TextureSelectionService).open(description.source, description.roots);

  return { container, files };
}
