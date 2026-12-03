/** @gqlType */
export type User = {
  /** @gqlField */
  readonly name: string,
  /** @gqlField */
  readonly email: ?string,
};

/** @gqlInput */
export type UserFilter = {
  readonly name: string,
};

/** @gqlQueryField */
export function users(args: {
  readonly filter: UserFilter,
}): $ReadOnlyArray<User> {
  return [];
}
