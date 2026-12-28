import { resolve } from "node:path";

import { listReferencePages } from "#/reference/reference-pages";
import { isWrittenPage } from "#/reference/written-page";

const ROOT: string = resolve(import.meta.dirname, "..");

export default {
  paths: () =>
    listReferencePages(ROOT)
      .filter(({ path }) => !isWrittenPage(ROOT, path))
      .map(({ content, path }) => ({ params: { page: path }, content })),
};
