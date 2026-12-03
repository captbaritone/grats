/** @gqlEnum */
export enum Status {
  Active,
  'Archived',
}

/** @gqlQueryField */
export function status(): Status {
  return Status.Active;
}
