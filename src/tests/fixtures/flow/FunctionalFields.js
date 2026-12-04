/** @gqlType */
type User = {|
  +firstName: string,
  +lastName: string,
|};

/** @gqlField */
export function fullName(user: User): string {
  return `${user.firstName} ${user.lastName}`;
}

/** @gqlQueryField */
export function me(): User {
  return { firstName: "Ada", lastName: "Lovelace" };
}

/** @gqlMutationField */
export async function rename(args: {| +firstName: string |}): Promise<User> {
  return { firstName: args.firstName, lastName: "Lovelace" };
}
