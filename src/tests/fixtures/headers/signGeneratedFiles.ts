// {"signGeneratedFiles": true, "schemaHeader": "# Generated SDL", "tsClientEnums": "enums.ts"}

/** @gqlEnum */
export enum Color {
  RED = "red",
  BLUE = "blue",
}

/** @gqlType */
type Query = unknown;

/** @gqlQueryField */
export function color(): Color {
  return Color.RED;
}
