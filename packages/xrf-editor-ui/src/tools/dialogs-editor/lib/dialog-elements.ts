import { DialogElementDescriptor } from "@xrf/ipc/types/xrf-dialog";

/**
 * Group of a node's elements that do the same kind of thing.
 */
export interface IDialogElementGroup {
  id: string;
  title: string;
  /** Meaning of the group, for a reader who does not know the engine's terms. */
  caption: string;
  elements: Array<DialogElementDescriptor>;
}

/**
 * Groups in the order they are shown, with the element kinds of each.
 */
const GROUPS: ReadonlyArray<{
  id: string;
  title: string;
  caption: string;
  kinds: ReadonlyArray<DialogElementDescriptor["kind"]>;
}> = [
  {
    caption: "What has to hold for this to be offered",
    id: "conditions",
    kinds: ["precondition", "hasInfo", "dontHasInfo"],
    title: "Conditions",
  },
  {
    caption: "What selecting it does to the world",
    id: "effects",
    kinds: ["giveInfo", "disableInfo", "action"],
    title: "Effects",
  },
  {
    caption: "Script the engine calls here",
    id: "script",
    kinds: ["initFunc", "scriptText"],
    title: "Script",
  },
  {
    caption: "Not part of the schema, kept as written",
    id: "unrecognised",
    kinds: ["unknown"],
    title: "Unrecognised",
  },
];

/**
 * Groups a node's elements by what they do.
 *
 * @param elements - Elements of the node, in document order.
 * @returns Groups that are not empty, in display order, each in document order.
 */
export function groupDialogElements(elements: ReadonlyArray<DialogElementDescriptor>): Array<IDialogElementGroup> {
  return GROUPS.map(({ id, title, caption, kinds }) => ({
    caption,
    elements: elements.filter((element: DialogElementDescriptor) => kinds.includes(element.kind)),
    id,
    title,
  })).filter((group: IDialogElementGroup) => group.elements.length > 0);
}
