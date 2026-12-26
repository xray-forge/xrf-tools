import { fetchBulk } from "@xrf/ipc";
import { levelsBulkRoutes } from "@xrf/ipc/commands/levels-bulk";
import { getPathName } from "@xrf/path";

/**
 * PNG of the screenshots directory: its file, its size and its pixels for the page.
 */
export interface ILevelViewerImage {
  path: string;
  name: string;
  width: number;
  height: number;
  /** Size of the PNG in bytes. */
  size: number;
  /** Object URL of the PNG, which its holder revokes when the image is replaced or deleted. */
  url: string;
}

/**
 * Byte offset of the width in a PNG, after the signature and the header's length and type.
 *
 * The width and height are big-endian words.
 */
const PNG_WIDTH_OFFSET: number = 16;

/**
 * Reads the width and height of a PNG from its header.
 */
export function readPngSize(bytes: Uint8Array): [number, number] {
  const view: DataView = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

  return [view.getUint32(PNG_WIDTH_OFFSET), view.getUint32(PNG_WIDTH_OFFSET + 4)];
}

/**
 * Reads a PNG of the screenshots directory for the page.
 */
export async function readLevelViewerImage(path: string): Promise<ILevelViewerImage> {
  const bytes: Uint8Array = new Uint8Array(await fetchBulk(levelsBulkRoutes.readScreenshot(path)));
  const [width, height]: [number, number] = readPngSize(bytes);

  return {
    height,
    name: getPathName(path),
    path,
    size: bytes.byteLength,
    url: URL.createObjectURL(new Blob([bytes as BlobPart], { type: "image/png" })),
    width,
  };
}

/**
 * Copies an image's pixels to the clipboard.
 */
export async function copyLevelViewerImage(image: ILevelViewerImage): Promise<void> {
  const blob: Blob = await fetch(image.url).then((response: Response) => response.blob());

  await navigator.clipboard.write([new ClipboardItem({ [blob.type]: blob })]);
}
