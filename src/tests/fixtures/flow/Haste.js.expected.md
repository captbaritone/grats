# flow/Haste.js

## Input

```js title="flow/Haste.js"
// {"moduleSystem": "haste"}
import type { Int } from "Types";

/** @gqlType */
export class Counter {
  /** @gqlField */
  value: Int;
}

/** @gqlQueryField */
export function counter(): Counter {
  return new Counter();
}
```

## Output

### SDL

```graphql
type Counter {
  value: Int
}

type Query {
  counter: Counter
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLInt } from "graphql";
import { counter as queryCounterResolver } from "Haste";
export function getSchema(): GraphQLSchema {
    const CounterType: GraphQLObjectType = new GraphQLObjectType({
        name: "Counter",
        fields() {
            return { value: {
                name: "value",
                type: GraphQLInt
            } };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { counter: {
                name: "counter",
                type: CounterType,
                resolve() {
                    return queryCounterResolver();
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [CounterType, QueryType]
    });
}
```