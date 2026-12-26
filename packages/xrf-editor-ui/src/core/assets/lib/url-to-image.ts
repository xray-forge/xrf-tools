import { XrfApplicationError } from "@xrf/errors";

/**
 * Decodes an object URL into an image element.
 *
 * The element keeps reading the URL, so the caller revokes it only when the image is no longer used.
 *
 * @param url - Object URL to decode; it is not revoked.
 * @returns The decoded image element.
 *
 * @throws {XrfApplicationError} When the image cannot be decoded.
 */
export function urlToImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject): void => {
    const image: HTMLImageElement = new Image();

    image.onload = () => resolve(image);
    image.onerror = () => reject(new XrfApplicationError(`Failed to decode image from ${url}`));

    image.src = url;
  });
}
