import { SxProps, Theme } from "#/theme/styles";

/**
 * Identifying props of a component's rendered element.
 */
export interface BaseComponentProps {
  ["data-testid"]?: string;
  id?: string;
  className?: string;
}

/**
 * Base props of a component that also accepts caller styles.
 */
export interface StyledComponentProps extends BaseComponentProps {
  /** Styles applied after the defaults: an object, a theme callback or an ordered array. */
  sx?: SxProps<Theme>;
}
