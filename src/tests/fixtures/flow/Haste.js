// {"moduleSystem": "haste"}
import type { Int } from "Types";

/** @gqlType */
export class Counter {
  /** @gqlField */
  value: Int;
}

/** @gqlQueryField */
export function counter(): Counter {
  return new Counter();
}
