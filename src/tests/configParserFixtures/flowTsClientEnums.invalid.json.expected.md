# flowTsClientEnums.invalid.json

## Input

```json title="flowTsClientEnums.invalid.json"
{
  "language": "flow",
  "tsClientEnums": "./enums.ts"
}
```

## Output

### Error Report

```text
config.json:3:20 - error: Invalid Grats config: `tsClientEnums` is a TypeScript file, but `language` is `"flow"`, so Grats writes it as JavaScript with Flow types. Give it a `.js` extension.

3   "tsClientEnums": "./enums.ts"
                     ~~~~~~~~~~~~
```