/**
 * Explains why the texture tree is empty.
 *
 * @param isLoading - Whether the textures are still being listed.
 * @param total - Number of textures in the roots, before filtering.
 * @param filterCount - Number of selected filters.
 * @returns Text to show instead of the rows.
 */
export function describeEmptyTextureTree(isLoading: boolean, total: number, filterCount: number): string {
  if (isLoading) {
    return "Listing textures…";
  }

  return total && filterCount ? "No textures match the selected filters." : "No textures found under this root.";
}
