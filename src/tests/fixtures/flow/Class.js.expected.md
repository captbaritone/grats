# flow/Class.js

## Input

```js title="flow/Class.js"
import type { Int } from "../../../Types";

/** @gqlContext */
type Context = {|
  +greeting: string,
|};

/** @gqlType */
export class Greeter {
  /** @gqlField */
  name: string;

  /** @gqlField */
  greet(args: {| +punctuation: string |}, context: Context): string {
    return `${context.greeting}, ${this.name}${args.punctuation}`;
  }

  /** @gqlField */
  async count(args: {| +times?: ?Int |}): Promise<Int> {
    return args.times ?? 1;
  }

  /** @gqlQueryField */
  static greeter(): Greeter {
    return new Greeter();
  }
}
```

## Output

### SDL

```graphql
type Greeter {
  count(times: Int): Int
  greet(punctuation: String!): String
  name: String
}

type Query {
  greeter: Greeter
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLInt, GraphQLString, GraphQLNonNull } from "graphql";
import { Greeter as queryGreeterResolver } from "./Class";
export function getSchema(): GraphQLSchema {
    const GreeterType: GraphQLObjectType = new GraphQLObjectType({
        name: "Greeter",
        fields() {
            return {
                count: {
                    name: "count",
                    type: GraphQLInt,
                    args: { times: { type: GraphQLInt } }
                },
                greet: {
                    name: "greet",
                    type: GraphQLString,
                    args: { punctuation: { type: new GraphQLNonNull(GraphQLString) } },
                    resolve(source, args, context) {
                        return source.greet(args, context);
                    }
                },
                name: {
                    name: "name",
                    type: GraphQLString
                }
            };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { greeter: {
                name: "greeter",
                type: GreeterType,
                resolve() {
                    return queryGreeterResolver.greeter();
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [GreeterType, QueryType]
    });
}
```