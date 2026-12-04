# hasteImportModuleSpecifierEnding.invalid.json

## Input

```json title="hasteImportModuleSpecifierEnding.invalid.json"
{
  "moduleSystem": "haste",
  "importModuleSpecifierEnding": ".js"
}
```

## Output

### Error Report

```text
config.json:3:34 - error: Invalid Grats config: `importModuleSpecifierEnding` can't be set when `moduleSystem` is `"haste"`, since Grats imports modules by their names.

3   "importModuleSpecifierEnding": ".js"
                                   ~~~~~
```