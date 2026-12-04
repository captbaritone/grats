# flow/InterfacesAndUnions.js

## Input

```js title="flow/InterfacesAndUnions.js"
import type { ID } from "../../../Types";

/** @gqlInterface */
export interface Node {
  /** @gqlField */
  +id: ID;
}

/** @gqlType */
export class User implements Node {
  __typename: "User" = "User";
  /** @gqlField */
  id: ID;
  /** @gqlField */
  name: string;
}

/** @gqlType */
export type Bot = {|
  +__typename: "Bot",
  /** @gqlField */
  +id: ID,
|};

/** @gqlUnion */
export type Actor = User | Bot;

/** @gqlQueryField */
export function node(args: {| +id: ID |}): ?Node {
  return null;
}

/** @gqlQueryField */
export function actors(): $ReadOnlyArray<Actor> {
  return [];
}
```

## Output

### SDL

```graphql
union Actor = Bot | User

interface Node {
  id: ID
}

type Bot {
  id: ID
}

type Query {
  actors: [Actor!]
  node(id: ID!): Node
}

type User implements Node {
  id: ID
  name: String
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLList, GraphQLNonNull, GraphQLUnionType, GraphQLID, GraphQLString, GraphQLInterfaceType } from "graphql";
import { actors as queryActorsResolver, node as queryNodeResolver } from "./InterfacesAndUnions";
export function getSchema(): GraphQLSchema {
    const BotType: GraphQLObjectType = new GraphQLObjectType({
        name: "Bot",
        fields() {
            return { id: {
                name: "id",
                type: GraphQLID
            } };
        }
    });
    const NodeType: GraphQLInterfaceType = new GraphQLInterfaceType({
        name: "Node",
        fields() {
            return { id: {
                name: "id",
                type: GraphQLID
            } };
        }
    });
    const UserType: GraphQLObjectType = new GraphQLObjectType({
        name: "User",
        fields() {
            return {
                id: {
                    name: "id",
                    type: GraphQLID
                },
                name: {
                    name: "name",
                    type: GraphQLString
                }
            };
        },
        interfaces() {
            return [NodeType];
        }
    });
    const ActorType: GraphQLUnionType = new GraphQLUnionType({
        name: "Actor",
        types() {
            return [BotType, UserType];
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return {
                actors: {
                    name: "actors",
                    type: new GraphQLList(new GraphQLNonNull(ActorType)),
                    resolve() {
                        return queryActorsResolver();
                    }
                },
                node: {
                    name: "node",
                    type: NodeType,
                    args: { id: { type: new GraphQLNonNull(GraphQLID) } },
                    resolve(_source, args) {
                        return queryNodeResolver(args);
                    }
                }
            };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [
            ActorType,
            NodeType,
            BotType,
            QueryType,
            UserType
        ]
    });
}
```