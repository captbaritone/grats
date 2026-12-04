//! Builds Flow projects whose modules import each other with Haste, as the
//! `grats` binary does. The fixtures in `src/tests/fixtures/flow` cover Flow
//! files one at a time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Writes `files` to a new project directory, replacing any previous one.
fn write_project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).expect("Expected to remove the previous project");
    }
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().expect("Expected a directory"))
            .expect("Expected to create the directory");
        fs::write(path, text).expect("Expected to write the file");
    }
    root
}

/// Runs `grats` with the config at `config`, relative to `root`, and returns
/// what it printed to stderr if it failed.
fn grats(root: &Path, config: &str) -> Result<(), String> {
    let output = Command::new(env!("CARGO_BIN_EXE_grats"))
        .arg("--tsconfig")
        .arg(root.join(config))
        .current_dir(root)
        .output()
        .expect("Expected to run grats");
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).expect("Expected to read the file")
}

/// The config of a Flow project using Haste, which needn't be named
/// `tsconfig.json`.
const CONFIG: &str = r#"{
  "include": ["src"],
  "grats": {
    "language": "flow",
    "moduleSystem": "haste",
    "graphqlSchema": "./schema.graphql",
    "tsSchema": "./src/GratsSchema.js",
    "schemaHeader": null,
    "tsSchemaHeader": null
  }
}"#;

/// The project's `grats` module, which declares Grats' types with Flow types,
/// as a Flow project needs.
const GRATS_MODULE: &str = r#"/**
 * @flow strict
 */

/** @gqlScalar */
export type Int = number;
/** @gqlScalar */
export type Float = number;
/** @gqlScalar */
export type ID = string;
"#;

const USER: &str = r#"/**
 * @flow strict
 */

import type {Int} from 'grats';
import type {Status} from 'UserStatus';

/** @gqlType */
export type User = {|
  /** @gqlField */
  +name: string,
  /** @gqlField */
  +age: ?Int,
  /** @gqlField */
  +status: Status,
|};
"#;

const USER_STATUS: &str = r#"/**
 * @flow strict
 */

/** @gqlEnum */
export enum Status {
  Active = 'ACTIVE',
  Inactive = 'INACTIVE',
}
"#;

const USER_QUERIES: &str = r#"/**
 * @flow strict
 */

import type {ID} from 'grats';
import type {User} from 'User';

/** @gqlQueryField */
export function user(args: {| +id: ID |}): ?User {
  return null;
}
"#;

const SDL: &str = "enum Status {
  ACTIVE
  INACTIVE
}

type Query {
  user(id: ID!): User
}

type User {
  age: Int
  name: String
  status: Status
}
";

#[test]
fn modules_in_different_directories_import_each_other_by_name() {
    let root = write_project(
        "haste",
        &[
            ("grats.config.json", CONFIG),
            ("src/lib/grats.js", GRATS_MODULE),
            ("src/users/User.js", USER),
            ("src/users/UserStatus.js", USER_STATUS),
            ("src/queries/UserQueries.js", USER_QUERIES),
        ],
    );
    grats(&root, "grats.config.json").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(read(&root, "schema.graphql"), SDL);
    let schema = read(&root, "src/GratsSchema.js");
    assert!(
        schema.contains(r#"import { user as queryUserResolver } from "UserQueries";"#),
        "Expected the schema to import its resolver by its module's name:\n{schema}"
    );
}

#[test]
fn an_import_of_a_module_outside_the_project_is_unresolved() {
    let queries = r#"import type {User} from 'User';

/** @gqlQueryField */
export function me(): User {
  throw new Error();
}
"#;
    let root = write_project(
        "haste-outside",
        &[
            ("grats.config.json", CONFIG),
            ("src/Queries.js", queries),
            // A module of that name which `include` doesn't include.
            ("other/User.js", USER),
        ],
    );
    let error = grats(&root, "grats.config.json").expect_err("Expected an error");
    assert!(
        error.contains("Unable to resolve type reference."),
        "Expected `User` to be unresolved:\n{error}"
    );
}
