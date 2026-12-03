import type { Float, ID, Int } from "../../../Types";

/**
 * A user of the app.
 * @gqlType
 */
export type User = {|
  /** @gqlField */
  +id: ID,
  /** @gqlField */
  +name: ?string,
  /** @gqlField */
  +age: Int,
  /** @gqlField */
  +score: Float,
  /** @gqlField */
  +nicknames: $ReadOnlyArray<string>,
  /** @gqlField */
  +friends: Array<?User>,
  /**
   * @gqlField
   * @deprecated Use `name` instead.
   */
  +displayName: string,
  // Not exposed in GraphQL.
  +password: string,
|};

/** @gqlQueryField */
export function me(): User {
  throw new Error("Not implemented");
}
