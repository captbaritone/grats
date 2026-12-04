# flow/SyntaxError.invalid.js

## Input

```js title="flow/SyntaxError.invalid.js"
/** @gqlType */
export type Thing = {|
  /** @gqlField */
  +value: = string,
|};
```

## Output

### Error Report

```text
src/tests/fixtures/flow/SyntaxError.invalid.js:4:11 - error: Unexpected token `=`, expected a type

4   +value: = string,
            ~
src/tests/fixtures/flow/SyntaxError.invalid.js:4:11 - error: Unexpected token `=`, expected the token `,`

4   +value: = string,
            ~
src/tests/fixtures/flow/SyntaxError.invalid.js:4:11 - error: Unexpected token `=`, expected an identifier

4   +value: = string,
            ~
src/tests/fixtures/flow/SyntaxError.invalid.js:4:13 - error: Unexpected token `string`, expected the token `:`

4   +value: = string,
              ~~~~~~
src/tests/fixtures/flow/SyntaxError.invalid.js:4:13 - error: Unexpected token `string`, expected the token `,`

4   +value: = string,
              ~~~~~~
src/tests/fixtures/flow/SyntaxError.invalid.js:4:19 - error: Unexpected token `,`, expected the token `:`

4   +value: = string,
                    ~
```