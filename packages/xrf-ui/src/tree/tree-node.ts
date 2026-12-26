/**
 * Node of a tree, regardless of the source of its data.
 */
export interface ITreeNode<T> {
  id: string;
  label: string;
  /** Consumer's data for the node, if it has any. */
  payload?: T;
  children?: ReadonlyArray<ITreeNode<T>>;
}
