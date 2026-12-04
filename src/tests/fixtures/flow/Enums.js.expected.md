# flow/Enums.js

## Input

```js title="flow/Enums.js"
/** @gqlEnum */
export enum Status {
  Active,
  Inactive,
}

/** @gqlEnum */
export enum Size of string {
  /** The smallest size. */
  Small = "small",
  Large = "large",
}

/** @gqlEnum */
export type Color = "RED" | "GREEN";

/** @gqlType */
export type Shirt = {|
  /** @gqlField */
  +status: Status,
  /** @gqlField */
  +size: Size,
  /** @gqlField */
  +color: Color,
|};

/** @gqlQueryField */
export function shirts(args: {| +size: Size |}): $ReadOnlyArray<Shirt> {
  return [];
}
```

## Output

### SDL

```graphql
enum Color {
  GREEN
  RED
}

enum Size {
  large
  """The smallest size."""
  small
}

enum Status {
  Active
  Inactive
}

type Query {
  shirts(size: Size!): [Shirt!]
}

type Shirt {
  color: Color
  size: Size
  status: Status
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLList, GraphQLNonNull, GraphQLEnumType } from "graphql";
import { shirts as queryShirtsResolver } from "./Enums";
export function getSchema(): GraphQLSchema {
    const ColorType: GraphQLEnumType = new GraphQLEnumType({
        name: "Color",
        values: {
            GREEN: { value: "GREEN" },
            RED: { value: "RED" }
        }
    });
    const SizeType: GraphQLEnumType = new GraphQLEnumType({
        name: "Size",
        values: {
            large: { value: "large" },
            small: {
                description: "The smallest size.",
                value: "small"
            }
        }
    });
    const StatusType: GraphQLEnumType = new GraphQLEnumType({
        name: "Status",
        values: {
            Active: { value: "Active" },
            Inactive: { value: "Inactive" }
        }
    });
    const ShirtType: GraphQLObjectType = new GraphQLObjectType({
        name: "Shirt",
        fields() {
            return {
                color: {
                    name: "color",
                    type: ColorType
                },
                size: {
                    name: "size",
                    type: SizeType
                },
                status: {
                    name: "status",
                    type: StatusType
                }
            };
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { shirts: {
                name: "shirts",
                type: new GraphQLList(new GraphQLNonNull(ShirtType)),
                args: { size: { type: new GraphQLNonNull(SizeType) } },
                resolve(_source, args) {
                    return queryShirtsResolver(args);
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [
            ColorType,
            SizeType,
            StatusType,
            QueryType,
            ShirtType
        ]
    });
}
```