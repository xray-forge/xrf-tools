import { type HTMLElement, NodeType } from "node-html-parser";

import { getAreaTitle } from "#/areas/areas";
import type { ISitePage } from "#/site/site-page";

/**
 * One heading of the site with the text under it, which search finds as a result of its own.
 */
export interface ISearchRecord {
  /** Address within the site, without a leading slash. A page's title has no anchor. */
  path: string;
  /** Title of the area the page is in. */
  area: string;
  title: string;
  /** Titles of the headings this one stands under, outermost first. */
  parents: Array<string>;
  /** Text up to the next heading. */
  text: string;
}

const HEADING_TAG: RegExp = /^H([1-6])$/;

/**
 * Parts of a rendered page that are controls or labels, and the code of a collapsed block, which repeats the page.
 */
const IGNORED_SELECTOR: string = "button, thead, .header-anchor, .lang, .line-numbers-wrapper, details pre";

interface ISection {
  id: string;
  level: number;
  title: string;
  texts: Array<string>;
}

/**
 * Splits a page into one record per heading, leaving out a heading that only groups the ones below it.
 *
 * @returns The records in page order, or none for a page outside every area.
 */
export function readSearchRecords(page: ISitePage): Array<ISearchRecord> {
  const area: string | null = getAreaTitle(page.path);
  const source: HTMLElement | null = page.document.querySelector(".vp-doc");

  if (!area || !source) {
    return [];
  }

  const content: HTMLElement = source.clone() as HTMLElement;

  content.querySelectorAll(IGNORED_SELECTOR).forEach((element) => element.remove());
  content
    .querySelectorAll("tr")
    .filter(isIndexRow)
    .forEach((row) => row.remove());
  // Nothing but a border parts the cells of a table.
  content.querySelectorAll("td").forEach((cell) => cell.insertAdjacentHTML("beforeend", " "));

  const sections: Array<ISection> = [];

  collectSections(content, sections);

  return toRecords({ area, page: page.path, sections });
}

/**
 * Returns whether a table's row only leads to an entry of the same page, which has a record of its own.
 */
function isIndexRow(row: HTMLElement): boolean {
  return Boolean(row.querySelector("td")?.querySelector("a[href^='#']"));
}

function collectSections(element: HTMLElement, sections: Array<ISection>): void {
  for (const node of element.childNodes) {
    if (node.nodeType !== NodeType.ELEMENT_NODE) {
      sections.at(-1)?.texts.push(node.text);

      continue;
    }

    const child: HTMLElement = node as HTMLElement;
    const heading: RegExpExecArray | null = HEADING_TAG.exec(child.tagName);

    if (heading && child.id) {
      sections.push({ id: child.id, level: Number(heading[1]), title: toPlainText(child.text), texts: [] });
    } else if (child.querySelector("h1, h2, h3, h4, h5, h6")) {
      collectSections(child, sections);
    } else {
      sections.at(-1)?.texts.push(child.structuredText);
    }
  }
}

function toRecords({
  area,
  page,
  sections,
}: {
  area: string;
  page: string;
  sections: Array<ISection>;
}): Array<ISearchRecord> {
  const open: Array<ISection> = [];

  return sections.flatMap((section, index) => {
    while (open.length && open[open.length - 1].level >= section.level) {
      open.pop();
    }

    const parents: Array<string> = open.map((parent) => parent.title);
    const text: string = toPlainText(section.texts.join(" "));
    const isGroup: boolean = section.level > 1 && !text && sections[index + 1]?.level > section.level;

    open.push(section);

    return isGroup
      ? []
      : [{ path: section.level === 1 ? page : `${page}#${section.id}`, area, title: section.title, parents, text }];
  });
}

/**
 * Collapses white space and drops the zero-width space of a heading's anchor.
 */
function toPlainText(text: string): string {
  return text.replaceAll("\u200B", "").replace(/\s+/g, " ").trim();
}
