import type { Int } from "../../../Types";

/** @gqlInput */
export type UserInput = {|
  +name: string,
  +age?: ?Int,
  +tags: $ReadOnlyArray<string>,
|};

/** @gqlQueryField */
export function createUser(args: {| +input: UserInput |}): string {
  return args.input.name;
}
