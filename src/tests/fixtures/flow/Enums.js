/** @gqlEnum */
export enum Status {
  Active,
  Inactive,
}

/** @gqlEnum */
export enum Size of string {
  /** The smallest size. */
  Small = "small",
  Large = "large",
}

/** @gqlEnum */
export type Color = "RED" | "GREEN";

/** @gqlType */
export type Shirt = {|
  /** @gqlField */
  +status: Status,
  /** @gqlField */
  +size: Size,
  /** @gqlField */
  +color: Color,
|};

/** @gqlQueryField */
export function shirts(args: {| +size: Size |}): $ReadOnlyArray<Shirt> {
  return [];
}
