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

/** The stamp the texture file carries as first read. */
export const MOCK_TEXTURE_STAMP: FileStamp = { modifiedMs: 1, size: 3 };

/** What the editor's writes did to the files, as the mocked backend keeps them. */
export interface IMockTextureFiles {
  /** The descriptor's fields each save wrote. */
  saves: Array<TexturesSaveRequest>;
  /** The texture file's stamp now. */
  stamp: FileStamp;
}

/**
 * @param overrides - Fields to replace.
 * @returns A loose texture with files of its own to write, its file stamped as first read.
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
 * Answers what the editor asks of the backend as a texture tree would: a save writes the descriptor and, where it
 * names one, the texture, which then carries a new stamp; describing reads both back.
 *
 * @param description - The texture as first described.
 * @param responses - Answers to replace.
 * @returns What the writes did, kept as they happen.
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
 * Builds the editor's container from the tool's own bindings with a texture open. It is not provisioned: a rendered
 * workspace provisions it, and a test of services provisions it itself.
 *
 * @param description - The texture to open.
 * @param responses - Answers to replace.
 * @returns The container and what the writes did.
 */
export async function mockTexturesEditor(
  description: TextureDescription = mockWritableTexture(),
  responses: IpcCommandMocks = {}
): Promise<{ container: Container; files: IMockTextureFiles }> {
  const files: IMockTextureFiles = mockTextureEditorCommands(description, responses);

  // From the tool's own bindings, so a service that grows a dependency cannot pass here while throwing in the app.
  const runtime = await TEXTURES_EDITOR_TOOL.load?.();
  const container: Container = mockContainer([...((runtime?.container?.bindings ?? []) as Array<Binding>)]);

  await container.get(TextureSelectionService).open(description.source, description.roots);

  return { container, files };
}
