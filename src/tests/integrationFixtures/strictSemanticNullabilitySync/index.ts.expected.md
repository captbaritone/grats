# strictSemanticNullabilitySync/index.ts

## Input

```ts title="strictSemanticNullabilitySync/index.ts"
// { "strictSemanticNullability": true }
import { graphqlSync } from "graphql";
import { getSchema } from "./schema.js";

/** @gqlQueryField */
export function greeting(): string {
  return "Hello";
}

/** @gqlQueryField */
export function me(): User {
  return new User("Alice");
}

/** @gqlType */
class User {
  constructor(name: string) {
    this.name = name;
  }
  /** @gqlField */
  name: string;
}

// `graphqlSync` reports an error if any resolver returns a Promise, so
// semantically non-null fields with sync resolvers must stay sync.
/** @gqlQueryField */
export function syncExecution(): string {
  const result = graphqlSync({
    schema: getSchema(),
    source: "{ greeting me { name } }",
  });
  return JSON.stringify(result);
}

export const query = `
  query {
    syncExecution
  }
`;
```

## Output

### Query Result

```json
{
  "data": {
    "syncExecution": "{\"data\":{\"greeting\":\"Hello\",\"me\":{\"name\":\"Alice\"}}}"
  }
}
```