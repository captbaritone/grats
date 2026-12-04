# flow/ReadonlyProperties.js

## Input

```js title="flow/ReadonlyProperties.js"
/** @gqlType */
export type User = {
  /** @gqlField */
  readonly name: string,
  /** @gqlField */
  readonly email: ?string,
};

/** @gqlInput */
export type UserFilter = {
  readonly name: string,
};

/** @gqlQueryField */
export function users(args: {
  readonly filter: UserFilter,
}): $ReadOnlyArray<User> {
  return [];
}
```

## Output

### SDL

```graphql
input UserFilter {
  name: String!
}

type Query {
  users(filter: UserFilter!): [User!]
}

type User {
  email: String
  name: String
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLList, GraphQLNonNull, GraphQLString, GraphQLInputObjectType } from "graphql";
import { users as queryUsersResolver } from "./ReadonlyProperties";
export function getSchema(): GraphQLSchema {
    const UserType: GraphQLObjectType = new GraphQLObjectType({
        name: "User",
        fields() {
            return {
                email: {
                    name: "email",
                    type: GraphQLString
                },
                name: {
                    name: "name",
                    type: GraphQLString
                }
            };
        }
    });
    const UserFilterType: GraphQLInputObjectType = new GraphQLInputObjectType({
        name: "UserFilter",
        fields() {
            return { name: {
                name: "name",
                type: new GraphQLNonNull(GraphQLString)
            } };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { users: {
                name: "users",
                type: new GraphQLList(new GraphQLNonNull(UserType)),
                args: { filter: { type: new GraphQLNonNull(UserFilterType) } },
                resolve(_source, args) {
                    return queryUsersResolver(args);
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [
            UserFilterType,
            QueryType,
            UserType
        ]
    });
}
```