# flow/ResolverMap.js

## Input

```js title="flow/ResolverMap.js"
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
```

## Output

### SDL

```graphql
type Query {
  user(id: ID!): User
}

type User {
  greeting(salutation: String!): String
  name: String
}
```

### TypeScript

```ts
import type { GqlResolverMap } from "grats";
import { user as queryUserResolver, greeting as userGreetingResolver } from "ResolverMap";
export function getResolverMap(): GqlResolverMap {
    return {
        Query: { user(_source, args) {
            return queryUserResolver(args);
        } },
        User: { greeting(source, args) {
            return userGreetingResolver(source, args);
        } }
    };
}
```