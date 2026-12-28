/**
 * Page of the reference, which the site writes from a program's description.
 */
export interface IReferencePage {
  /** Address within the site, such as `game/settings/view/index`. */
  path: string;
  /** Markdown of the page, or without a title, of the generated part of a page that must be written by hand. */
  content: string;
}
