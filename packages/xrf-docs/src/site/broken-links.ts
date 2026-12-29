import type { ISite, ISitePage } from "#/site/site-page";

/**
 * Link that leads nowhere within the site.
 */
export interface IBrokenLink {
  /** Address of the page that holds the link. */
  page: string;
  /** Link as written in the page. */
  href: string;
  reason: string;
}

/**
 * Origin the site's own addresses are resolved against, so every other origin is an outside link.
 */
const SITE_ORIGIN: string = "https://site.invalid";

/**
 * Finds the links, images and videos that name a missing page, file or heading of the site.
 *
 * Links to other sites are not checked.
 *
 * @param site - Built site.
 * @param base - Path the site is served under, with a slash at both ends.
 */
export function findBrokenLinks(site: ISite, base: string): Array<IBrokenLink> {
  const anchors: Map<string, Set<string>> = new Map(site.pages.map((page) => [page.path, readAnchors(page)]));

  return site.pages.flatMap((page) =>
    readTargets(page).flatMap((href) => {
      const reason: string | null = getBrokenReason({ anchors, base, files: site.files, href, page: page.path });

      return reason ? [{ page: page.path, href, reason }] : [];
    })
  );
}

function readAnchors(page: ISitePage): Set<string> {
  return new Set(page.document.querySelectorAll("[id]").map((element) => element.id));
}

function readTargets(page: ISitePage): Array<string> {
  const links: Array<string | undefined> = page.document
    .querySelectorAll("a[href]")
    .map((element) => element.getAttribute("href"));
  const media: Array<string | undefined> = page.document
    .querySelectorAll("img, video, source")
    .flatMap((element) => [element.getAttribute("src"), element.getAttribute("poster")]);

  return [...new Set([...links, ...media].filter((target) => target !== undefined))];
}

interface ILinkContext {
  anchors: Map<string, Set<string>>;
  base: string;
  files: Set<string>;
  href: string;
  /** Address of the page that holds the link. */
  page: string;
}

function getBrokenReason({ anchors, base, files, href, page }: ILinkContext): string | null {
  const url: URL = new URL(href, `${SITE_ORIGIN}${base}${page}`);

  if (url.origin !== SITE_ORIGIN) {
    return null;
  }

  if (!url.pathname.startsWith(base)) {
    return `outside ${base}`;
  }

  const target: string = decodeURIComponent(url.pathname.slice(base.length));
  const targetAnchors: Set<string> | undefined = anchors.get(target);

  if (!targetAnchors) {
    return files.has(target) ? null : "no such page or file";
  }

  const anchor: string = decodeURIComponent(url.hash.slice(1));

  return anchor && !targetAnchors.has(anchor) ? "no such heading" : null;
}
