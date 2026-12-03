# flow/FunctionalFields.js

## Input

```js title="flow/FunctionalFields.js"
/** @gqlType */
type User = {|
  +firstName: string,
  +lastName: string,
|};

/** @gqlField */
export function fullName(user: User): string {
  return `${user.firstName} ${user.lastName}`;
}

/** @gqlQueryField */
export function me(): User {
  return { firstName: "Ada", lastName: "Lovelace" };
}

/** @gqlMutationField */
export async function rename(args: {| +firstName: string |}): Promise<User> {
  return { firstName: args.firstName, lastName: "Lovelace" };
}
```

## Output

### SDL

```graphql
type Mutation {
  rename(firstName: String!): User
}

type Query {
  me: User
}

type User {
  fullName: String
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLString, GraphQLNonNull } from "graphql";
import { fullName as userFullNameResolver, me as queryMeResolver, rename as mutationRenameResolver } from "./FunctionalFields";
export function getSchema(): GraphQLSchema {
    const UserType: GraphQLObjectType = new GraphQLObjectType({
        name: "User",
        fields() {
            return { fullName: {
                name: "fullName",
                type: GraphQLString,
                resolve(source) {
                    return userFullNameResolver(source);
                }
            } };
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
    const MutationType: GraphQLObjectType = new GraphQLObjectType({
        name: "Mutation",
        fields() {
            return { rename: {
                name: "rename",
                type: UserType,
                args: { firstName: { type: new GraphQLNonNull(GraphQLString) } },
                resolve(_source, args) {
                    return mutationRenameResolver(args);
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        mutation: MutationType,
        types: [
            MutationType,
            QueryType,
            UserType
        ]
    });
}
```