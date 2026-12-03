import type { ID } from "../../../Types";

/** @gqlInterface */
export interface Node {
  /** @gqlField */
  +id: ID;
}

/** @gqlType */
export class User implements Node {
  __typename: "User" = "User";
  /** @gqlField */
  id: ID;
  /** @gqlField */
  name: string;
}

/** @gqlType */
export type Bot = {|
  +__typename: "Bot",
  /** @gqlField */
  +id: ID,
|};

/** @gqlUnion */
export type Actor = User | Bot;

/** @gqlQueryField */
export function node(args: {| +id: ID |}): ?Node {
  return null;
}

/** @gqlQueryField */
export function actors(): $ReadOnlyArray<Actor> {
  return [];
}
