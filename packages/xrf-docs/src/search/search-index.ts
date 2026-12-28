import { close, createIndex } from "pagefind";

import { toIndexedHtml } from "#/search/indexed-html";
import type { ISearchRecord } from "#/search/search-record";

/**
 * Writes a Pagefind index with one record for each heading of the site.
 *
 * @param options - What to index and where to write it.
 * @param options.base - Path the site is served under, with a slash at both ends.
 * @param options.outputPath - Directory to write, replaced if it exists.
 * @param options.records - Records to index.
 * @throws {Error} If Pagefind refuses a record or cannot write the index.
 */
export async function writeSearchIndex({
  base,
  outputPath,
  records,
}: {
  base: string;
  outputPath: string;
  records: ReadonlyArray<ISearchRecord>;
}): Promise<void> {
  try {
    const { errors, index } = await createIndex({ forceLanguage: "en" });

    if (!index) {
      throw new Error(`Pagefind did not start: ${errors.join("; ")}`);
    }

    for (const record of records) {
      ensureNoErrors(await index.addHTMLFile({ content: toIndexedHtml(record), url: `${base}${record.path}` }));
    }

    ensureNoErrors(await index.writeFiles({ outputPath }));
  } finally {
    await close();
  }
}

function ensureNoErrors({ errors }: { errors: Array<string> }): void {
  if (errors.length) {
    throw new Error(`Pagefind failed: ${errors.join("; ")}`);
  }
}
