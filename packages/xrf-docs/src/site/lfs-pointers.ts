import { open } from "node:fs/promises";
import { join } from "node:path";

/**
 * Start of the text that Git leaves in place of a file it has not fetched from Git LFS.
 */
const POINTER_START: Buffer = Buffer.from("version https://git-lfs.github.com/spec/");

/**
 * Finds the files that hold a Git LFS pointer instead of their contents, which a browser would show as broken.
 *
 * @param directory - Directory of the built site.
 * @param files - Paths of its files from that directory.
 */
export async function findLfsPointers(directory: string, files: Iterable<string>): Promise<Array<string>> {
  const pointers: Array<string> = [];

  for (const file of files) {
    if (await isLfsPointer(join(directory, file))) {
      pointers.push(file);
    }
  }

  return pointers;
}

async function isLfsPointer(path: string): Promise<boolean> {
  await using file = await open(path);
  const { buffer, bytesRead } = await file.read(Buffer.alloc(POINTER_START.length), 0, POINTER_START.length, 0);

  return bytesRead === POINTER_START.length && buffer.equals(POINTER_START);
}
