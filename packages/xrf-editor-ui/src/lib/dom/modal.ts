/**
 * Elements that take the keyboard while on screen: a modal dialog, an open menu or an expanded menubar.
 */
const MODAL_SELECTOR: string = '[aria-modal="true"], [role="menu"], [role="menubar"]';

/**
 * Returns whether a modal dialog, a menu or a menubar is anywhere on the page.
 *
 * The whole page is searched, since a click on the backdrop can leave the focus outside the dialog.
 */
export function isModalOpen(): boolean {
  return document.querySelector(MODAL_SELECTOR) !== null;
}
