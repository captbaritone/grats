# flow/QuotedEnumMember.js

## Input

```js title="flow/QuotedEnumMember.js"
/** @gqlEnum */
export enum Status {
  Active,
  'Archived',
}

/** @gqlQueryField */
export function status(): Status {
  return Status.Active;
}
```

## Output

### SDL

```graphql
enum Status {
  Active
  Archived
}

type Query {
  status: Status
}
```

### TypeScript

```ts
import { GraphQLSchema, GraphQLObjectType, GraphQLEnumType } from "graphql";
import { status as queryStatusResolver } from "./QuotedEnumMember";
export function getSchema(): GraphQLSchema {
    const StatusType: GraphQLEnumType = new GraphQLEnumType({
        name: "Status",
        values: {
            Active: { value: "Active" },
            Archived: { value: "Archived" }
        }
    });
    const QueryType: GraphQLObjectType = new GraphQLObjectType({
        name: "Query",
        fields() {
            return { status: {
                name: "status",
                type: StatusType,
                resolve() {
                    return queryStatusResolver();
                }
            } };
        }
    });
    return new GraphQLSchema({
        query: QueryType,
        types: [StatusType, QueryType]
    });
}
```