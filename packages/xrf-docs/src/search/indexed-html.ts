import { getNameTokens } from "#/search/search-name";
import type { ISearchRecord } from "#/search/search-record";

/**
 * Weights of an entry's own title, of the headings above it and of its text.
 *
 * An option's name has to outweigh the command it belongs to, or a search for the command finds its options first. It
 * has to outweigh text too, since the text of one option often names another.
 */
const TITLE_WEIGHT: number = 10;
const PARENTS_WEIGHT: number = 0.2;
const TEXT_WEIGHT: number = 0.5;

/**
 * Returns the document Pagefind reads a record from. It is never served.
 */
export function toIndexedHtml(record: ISearchRecord): string {
  const { area, parents, text, title } = record;
  // An area's first page is named after the area.
  const trail: string = (parents[0] === area ? parents : [area, ...parents]).join(" › ");

  return [
    `<html lang="en"><body data-pagefind-body>`,
    `<h1 data-pagefind-weight="${TITLE_WEIGHT}" data-pagefind-meta="title">${escapeHtml(title)}</h1>`,
    `<p data-pagefind-weight="${PARENTS_WEIGHT}" data-pagefind-meta="trail">${escapeHtml(trail)}</p>`,
    `<p data-pagefind-weight="${TEXT_WEIGHT}" data-pagefind-meta="text">${escapeHtml(text)}</p>`,
    `<p data-pagefind-meta="names">${getNameTokens(record).join(" ")}</p>`,
    `</body></html>`,
  ].join("");
}

function escapeHtml(text: string): string {
  return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}
