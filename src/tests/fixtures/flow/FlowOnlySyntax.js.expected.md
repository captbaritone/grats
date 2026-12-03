# flow/FlowOnlySyntax.js

## Input

```js title="flow/FlowOnlySyntax.js"
import typeof Foo from "Foo";
import { type Bar, typeof Baz } from "Bar";
export type { Qux } from "Qux";

declare var __DEV__: boolean;
declare function invariant(condition: mixed, message: string): void;
declare export function exported(): void;

opaque type Token: string = string;
export opaque type Secret = string;

type Base = {| +base: number |};
type Spread = {| ...Base, +extra: string |};
type Keys = $Keys<Base>;
type Values = $Values<Base>;
type Fn = (string, number) => void;
type Generic<T: { ... } = {}> = $ReadOnly<T>;
type Indexed = Base["base"];
type OptionalIndexed = Base?.["base"];
type Tuple = [a: string, b?: number];
type Typeof = typeof __DEV__;
type Inexact = { foo: string, ... };
type Indexer = { [key: string]: number };
type Guard = (x: mixed) => x is string;

function checks(x: mixed): boolean %checks {
  return typeof x === "string";
}

const casted = (null: any);
const asCasted = null as any;

/** @gqlType */
export class Thing {
  /** @gqlField */
  name: string;
  #secret: string = "";
  static +version: number = 1;
  declare declared: string;

  constructor(name: string) {
    this.name = name;
  }

  /** @gqlField */
  shout(): string {
    return this.name.toUpperCase();
  }
}

/** @gqlQueryField */
export function thing(): Thing {
  return new Thing("thing");
}

export default Thing;
```

## Output

### SDL

```graphql
type Query {
  thing: Thing
}

type Thing {
  name: String
  shout: String
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLString } from "graphql";
import { thing as queryThingResolver } from "./FlowOnlySyntax";
export function getSchema(): GraphQLSchema {
    const ThingType: GraphQLObjectType = new GraphQLObjectType({
        name: "Thing",
        fields() {
            return {
                name: {
                    name: "name",
                    type: GraphQLString
                },
                shout: {
                    name: "shout",
                    type: GraphQLString
                }
            };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { thing: {
                name: "thing",
                type: ThingType,
                resolve() {
                    return queryThingResolver();
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [QueryType, ThingType]
    });
}
```