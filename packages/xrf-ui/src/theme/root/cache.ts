import { default as createCache, EmotionCache } from "@emotion/cache";
import { Nullable, Optional } from "@xrf/types";

const INSERTION_POINT_NAME: string = "emotion-insertion-point";

/**
 * Style caches by document; a cache never removes its rules, so a second one would duplicate them.
 */
const DOCUMENT_STYLE_CACHES: WeakMap<Document, EmotionCache> = new WeakMap();

/**
 * Returns the element after which Emotion inserts its rules, created at the top of `<head>` when absent.
 *
 * MUI's styles and Tailwind's utilities are both unlayered, so source order decides between them. By default Emotion
 * appends to `<head>`, after the application's stylesheet, and a utility would lose to a component's own `sx`. MUI's
 * `enableCssLayer` is not an option: jsdom has no cascade layers, so `getComputedStyle` would read empty in tests.
 *
 * @param document - Document that receives the styles.
 * @returns The insertion point.
 */
function getInsertionPoint(document: Document): HTMLElement {
  const existing: Nullable<HTMLElement> = document.querySelector(`meta[name="${INSERTION_POINT_NAME}"]`);

  if (existing) {
    return existing;
  }

  const created: HTMLMetaElement = document.createElement("meta");

  created.setAttribute("name", INSERTION_POINT_NAME);
  created.setAttribute("content", "");
  document.head.prepend(created);

  return created;
}

/**
 * Returns the style cache shared by every theme root of a document, created on first use.
 *
 * A cache per root would leave the styles of each unmounted root in `<head>`, where `getComputedStyle` still matches
 * them.
 *
 * @param document - Document that receives the styles.
 * @returns The document's Emotion style cache.
 */
export function getDocumentStyleCache(document: Document): EmotionCache {
  const existing: Optional<EmotionCache> = DOCUMENT_STYLE_CACHES.get(document);

  if (existing) {
    return existing;
  }

  const created: EmotionCache = createCache({ key: "css", speedy: true, insertionPoint: getInsertionPoint(document) });

  DOCUMENT_STYLE_CACHES.set(document, created);

  return created;
}
