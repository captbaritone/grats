# flow/TypeAlias.js

## Input

```js title="flow/TypeAlias.js"
import type { Float, ID, Int } from "../../../Types";

/**
 * A user of the app.
 * @gqlType
 */
export type User = {|
  /** @gqlField */
  +id: ID,
  /** @gqlField */
  +name: ?string,
  /** @gqlField */
  +age: Int,
  /** @gqlField */
  +score: Float,
  /** @gqlField */
  +nicknames: $ReadOnlyArray<string>,
  /** @gqlField */
  +friends: Array<?User>,
  /**
   * @gqlField
   * @deprecated Use `name` instead.
   */
  +displayName: string,
  // Not exposed in GraphQL.
  +password: string,
|};

/** @gqlQueryField */
export function me(): User {
  throw new Error("Not implemented");
}
```

## Output

### SDL

```graphql
type Query {
  me: User
}

"""A user of the app."""
type User {
  age: Int
  displayName: String @deprecated(reason: "Use `name` instead.")
  friends: [User]
  id: ID
  name: String
  nicknames: [String!]
  score: Float
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLInt, GraphQLString, GraphQLList, GraphQLID, GraphQLNonNull, GraphQLFloat } from "graphql";
import { me as queryMeResolver } from "./TypeAlias";
export function getSchema(): GraphQLSchema {
    const UserType: GraphQLObjectType = new GraphQLObjectType({
        name: "User",
        description: "A user of the app.",
        fields() {
            return {
                age: {
                    name: "age",
                    type: GraphQLInt
                },
                displayName: {
                    deprecationReason: "Use `name` instead.",
                    name: "displayName",
                    type: GraphQLString
                },
                friends: {
                    name: "friends",
                    type: new GraphQLList(UserType)
                },
                id: {
                    name: "id",
                    type: GraphQLID
                },
                name: {
                    name: "name",
                    type: GraphQLString
                },
                nicknames: {
                    name: "nicknames",
                    type: new GraphQLList(new GraphQLNonNull(GraphQLString))
                },
                score: {
                    name: "score",
                    type: GraphQLFloat
                }
            };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { me: {
                name: "me",
                type: UserType,
                resolve() {
                    return queryMeResolver();
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [QueryType, UserType]
    });
}
```