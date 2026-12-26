/**
 * Place in the open config that a panel asks the view to show.
 */
export type TConfigsReveal =
  /** Section, in either view. */
  | { kind: "section"; section: string }
  /** Line of the authored config, from one. */
  | { kind: "line"; line: number };
