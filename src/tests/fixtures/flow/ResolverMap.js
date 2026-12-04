// {"moduleSystem": "haste", "EXPERIMENTAL__emitResolverMap": true}
import type { ID } from "Types";

/** @gqlType */
export type User = {|
  /** @gqlField */
  +name: string,
|};

/** @gqlField */
export function greeting(user: User, args: {| +salutation: string |}): string {
  return `${args.salutation}, ${user.name}!`;
}

/** @gqlQueryField */
export function user(args: {| +id: ID |}): ?User {
  return null;
}
