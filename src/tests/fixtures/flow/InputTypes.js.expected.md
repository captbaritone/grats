# flow/InputTypes.js

## Input

```js title="flow/InputTypes.js"
import type { Int } from "../../../Types";

/** @gqlInput */
export type UserInput = {|
  +name: string,
  +age?: ?Int,
  +tags: $ReadOnlyArray<string>,
|};

/** @gqlQueryField */
export function createUser(args: {| +input: UserInput |}): string {
  return args.input.name;
}
```

## Output

### SDL

```graphql
input UserInput {
  age: Int
  name: String!
  tags: [String!]!
}

type Query {
  createUser(input: UserInput!): String
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLString, GraphQLNonNull, GraphQLInputObjectType, GraphQLInt, GraphQLList } from "graphql";
import { createUser as queryCreateUserResolver } from "./InputTypes";
export function getSchema(): GraphQLSchema {
    const UserInputType: GraphQLInputObjectType = new GraphQLInputObjectType({
        name: "UserInput",
        fields() {
            return {
                age: {
                    name: "age",
                    type: GraphQLInt
                },
                name: {
                    name: "name",
                    type: new GraphQLNonNull(GraphQLString)
                },
                tags: {
                    name: "tags",
                    type: new GraphQLNonNull(new GraphQLList(new GraphQLNonNull(GraphQLString)))
                }
            };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { createUser: {
                name: "createUser",
                type: GraphQLString,
                args: { input: { type: new GraphQLNonNull(UserInputType) } },
                resolve(_source, args) {
                    return queryCreateUserResolver(args);
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [UserInputType, QueryType]
    });
}
```