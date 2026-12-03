import type { Int } from "../../../Types";

/** @gqlContext */
type Context = {|
  +greeting: string,
|};

/** @gqlType */
export class Greeter {
  /** @gqlField */
  name: string;

  /** @gqlField */
  greet(args: {| +punctuation: string |}, context: Context): string {
    return `${context.greeting}, ${this.name}${args.punctuation}`;
  }

  /** @gqlField */
  async count(args: {| +times?: ?Int |}): Promise<Int> {
    return args.times ?? 1;
  }

  /** @gqlQueryField */
  static greeter(): Greeter {
    return new Greeter();
  }
}
