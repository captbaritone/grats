# flowTsSchema.invalid.json

## Input

```json title="flowTsSchema.invalid.json"
{
  "language": "flow",
  "tsSchema": "./schema.ts"
}
```

## Output

### Error Report

```text
config.json:3:15 - error: Invalid Grats config: `tsSchema` is a TypeScript file, but `language` is `"flow"`, so Grats writes it as JavaScript with Flow types. Give it a `.js` extension.

3   "tsSchema": "./schema.ts"
                ~~~~~~~~~~~~~
```