//! Grats' options, set under the `grats` key of `tsconfig.json`.
//!
//! `GratsConfig` is their spec: their docs, defaults and types are derived
//! from it as a JSON Schema (see [`json_schema`]), which is checked in as
//! `grats-config-schema.json` and rendered by the website's docs and
//! playground. Invalid options are reported with serde's errors.

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::config_file::Part;

/// Grats' options, set under the `grats` key of `tsconfig.json`. Each
/// description is a series of paragraphs, separated by blank lines.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct GratsConfig {
    /// Where Grats should write your schema file. Path is relative to the
    /// `tsconfig.json` file.
    pub graphql_schema: String,
    /// Where Grats should write your executable TypeScript schema file. Path
    /// is relative to the `tsconfig.json` file.
    pub ts_schema: String,
    /// Where Grats should write your TypeScript enums file. Path is relative
    /// to the `tsconfig.json` file.
    ///
    /// If enabled, Grats will require that all GraphQL enums be defined using
    /// exported TypeScript enums. Set to `null` to disable emitting this file.
    pub ts_client_enums: Option<String>,
    /// Should all fields be typed as nullable in accordance with GraphQL best
    /// practices?
    ///
    /// https://graphql.org/learn/best-practices/#nullability
    ///
    /// Individual fields can declare themselves as non-nullable by adding the
    /// docblock tag `@killsParentOnException`.
    pub nullable_by_default: bool,
    /// Experimental feature to add `@semanticNonNull` to all fields which have
    /// non-null TypeScript return types, but which are made nullable by the
    /// `nullableByDefault` option.
    ///
    /// This feature allows clients which handle errors out of band, for
    /// example by discarding responses with errors, to know which fields are
    /// expected to be non-null in the absence of errors.
    ///
    /// See https://grats.capt.dev/docs/guides/strict-semantic-nullability
    ///
    /// It is an error to enable `strictSemanticNullability` if
    /// `nullableByDefault` is false.
    pub strict_semantic_nullability: bool,
    /// A string to prepend to the generated schema text. Useful for copyright
    /// headers or instructions for how to regenerate the file. Set to `null`
    /// to omit the default header.
    #[serde(deserialize_with = "long_string")]
    #[schemars(with = "Option<LongString>")]
    pub schema_header: Option<String>,
    /// A string to prepend to the generated TypeScript schema file. Useful for
    /// copyright headers or instructions for how to regenerate the file. Set
    /// to `null` to omit the default header.
    #[serde(deserialize_with = "long_string")]
    #[schemars(with = "Option<LongString>")]
    pub ts_schema_header: Option<String>,
    /// A string to prepend to the TypeScript enums file generated when the
    /// `tsClientEnums` configuration option is set. Useful for copyright
    /// headers or instructions for how to regenerate the file. Set to `null`
    /// to omit the default header.
    #[serde(deserialize_with = "long_string")]
    #[schemars(with = "Option<LongString>")]
    pub ts_client_enums_header: Option<String>,
    /// Should Grats sign the files it generates, so tools can tell that they
    /// were generated and whether they were edited by hand since?
    ///
    /// If enabled, Grats adds a comment holding a SignedSource signature, as
    /// written by the `signedsource` npm package and Relay's compiler, to the
    /// top of the GraphQL schema, the executable schema and the enums module.
    /// The signature is a hash of the whole file, including its header. It
    /// doesn't change the `EXPERIMENTAL__emitMetadata` JSON file.
    pub sign_generated_files: bool,
    /// This option allows you to configure an extension that will be appended
    /// to the end of all import paths in the generated TypeScript schema file.
    ///
    /// When building a package that uses ES modules, import paths must not
    /// omit the file extension. In TypeScript code this generally means import
    /// paths must end with `.js`. By default, no ending is appended.
    pub import_module_specifier_ending: String,
    /// EXPERIMENTAL: THIS OPTION WILL BE RENAMED OR REMOVED IN A FUTURE RELEASE
    ///
    /// The language of your source files: `"typescript"`, or `"flow"` to read
    /// JavaScript files as Flow.
    ///
    /// In a Flow project, JavaScript files are part of the project, and Grats
    /// writes the executable schema as JavaScript with Flow types. `tsSchema`
    /// then defaults to `./schema.js`, and the default headers include
    /// `@flow`.
    #[schemars(extend("experimental" = true))]
    pub language: Language,
    /// EXPERIMENTAL: THIS OPTION WILL BE RENAMED OR REMOVED IN A FUTURE RELEASE
    ///
    /// How your modules import each other: `"node"`, by relative paths and
    /// package names, or `"haste"`, by globally unique module names.
    ///
    /// With `"haste"`, importing a module name which isn't a relative path
    /// imports the file in your project whose name, without its extension, is
    /// that module name, and the executable schema imports your modules by
    /// their names. A module name which no file in your project has, such as
    /// a package's, is resolved as it would be with `"node"`.
    #[schemars(extend("experimental" = true))]
    pub module_system: ModuleSystem,
    /// EXPERIMENTAL: THIS OPTION WILL BE RENAMED OR REMOVED IN A FUTURE RELEASE
    ///
    /// Emit a JSON file alongside the generated schema file containing
    /// metadata about the resolvers.
    #[serde(rename = "EXPERIMENTAL__emitMetadata")]
    #[schemars(extend("experimental" = true))]
    pub experimental_emit_metadata: bool,
    /// EXPERIMENTAL: THIS OPTION WILL BE RENAMED OR REMOVED IN A FUTURE RELEASE
    ///
    /// Instead of emitting a TypeScript file which creates a GraphQLSchema,
    /// emit a TypeScript file which creates a GraphQL Tools style Resolver
    /// Map.
    ///
    /// https://the-guild.dev/graphql/tools/docs/resolvers#resolver-map
    #[serde(rename = "EXPERIMENTAL__emitResolverMap")]
    #[schemars(extend("experimental" = true))]
    pub experimental_emit_resolver_map: bool,
}

impl Default for GratsConfig {
    fn default() -> Self {
        GratsConfig {
            graphql_schema: "./schema.graphql".to_string(),
            ts_schema: "./schema.ts".to_string(),
            ts_client_enums: None,
            nullable_by_default: true,
            strict_semantic_nullability: false,
            schema_header: Some(
                "# Schema generated by Grats (https://grats.capt.dev)\n\
                 # Do not manually edit. Regenerate by running `npx grats`."
                    .to_string(),
            ),
            ts_schema_header: Some(
                "/**\n \
                 * Executable schema generated by Grats (https://grats.capt.dev)\n \
                 * Do not manually edit. Regenerate by running `npx grats`.\n \
                 */"
                .to_string(),
            ),
            ts_client_enums_header: Some(
                "/**\n \
                 * TypeScript enum definitions generated by Grats (https://grats.capt.dev)\n \
                 * Do not manually edit. Regenerate by running `npx grats`.\n \
                 */"
                .to_string(),
            ),
            sign_generated_files: false,
            import_module_specifier_ending: String::new(),
            language: Language::default(),
            module_system: ModuleSystem::default(),
            experimental_emit_metadata: false,
            experimental_emit_resolver_map: false,
        }
    }
}

/// The language of a project's source files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Language {
    #[default]
    TypeScript,
    Flow,
}

/// How a project's modules import each other: `Node`, by relative paths and
/// package names, resolved like TypeScript's `moduleResolution: "bundler"`,
/// or `Haste`, by globally unique module names, each the name of a file
/// without its extension.
///
/// The variants have no docs of their own, since those would make their
/// schema a `oneOf`, which the website doesn't render.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum ModuleSystem {
    #[default]
    Node,
    Haste,
}

// The defaults of `tsSchema` and the headers in a Flow project, which differ
// from TypeScript's.
const FLOW_TS_SCHEMA: &str = "./schema.js";
const FLOW_TS_SCHEMA_HEADER: &str = "/**\n \
     * Executable schema generated by Grats (https://grats.capt.dev)\n \
     * Do not manually edit. Regenerate by running `npx grats`.\n \
     *\n \
     * @flow\n \
     */";
const FLOW_TS_CLIENT_ENUMS_HEADER: &str = "/**\n \
     * Enum definitions generated by Grats (https://grats.capt.dev)\n \
     * Do not manually edit. Regenerate by running `npx grats`.\n \
     *\n \
     * @flow\n \
     */";

/// The extensions of TypeScript files, which a Flow project can't write.
const TS_EXTENSIONS: [&str; 4] = [".ts", ".tsx", ".mts", ".cts"];

/// A string, which may be given as an array of lines.
#[derive(Deserialize, JsonSchema)]
#[serde(untagged, expecting = "expected a string or an array of strings")]
enum LongString {
    String(String),
    Lines(Vec<String>),
}

fn long_string<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(
        Option::<LongString>::deserialize(deserializer)?.map(|value| match value {
            LongString::String(string) => string,
            LongString::Lines(lines) => lines.join("\n"),
        }),
    )
}

/// The JSON Schema of the options.
pub fn json_schema() -> Schema {
    schemars::schema_for!(GratsConfig)
}

/// A validated config, and the warnings to report about it.
#[derive(Debug, Serialize)]
pub struct ValidatedConfig {
    pub config: GratsConfig,
    pub warnings: Vec<String>,
}

/// Why the `grats` key of `tsconfig.json` is invalid, and where.
#[derive(Debug, Clone)]
pub struct ConfigError {
    /// The keys leading from the `grats` object to the offending member, so a
    /// diagnostic can point at it. Empty for the `grats` value itself.
    pub path: Vec<String>,
    /// Which part of that member is wrong: the key, where the option
    /// shouldn't be there at all, or the value it's set to.
    pub part: Part,
    pub message: String,
}

/// Options which Grats no longer supports, and how to migrate away from each.
const REMOVED_OPTIONS: [(&str, &str); 1] = [(
    "reportTypeScriptTypeErrors",
    "Grats no longer type checks your code. Run `tsc` to report TypeScript type errors.",
)];

/// Validates the `grats` key of `tsconfig.json`, filling in the defaults of
/// options it doesn't set.
pub fn validate_grats_options(options: Option<&Value>) -> Result<ValidatedConfig, ConfigError> {
    let mut options = match options {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(options)) => options.clone(),
        Some(_) => {
            return Err(ConfigError {
                path: Vec::new(),
                part: Part::Value,
                message: "Expected the Grats config to be an object.".to_string(),
            });
        }
    };
    if let Some((key, removed)) = REMOVED_OPTIONS
        .iter()
        .find(|(key, _)| options.contains_key(*key))
    {
        return Err(ConfigError {
            path: vec![key.to_string()],
            part: Part::Key,
            message: format!("The Grats config option `{key}` has been removed. {removed}"),
        });
    }
    let schema = json_schema();
    let warnings = options
        .iter()
        .filter(|(key, value)| {
            schema.as_value()["properties"][key]["experimental"] == true && !value.is_null()
        })
        .map(|(key, _)| format!(
            "Grats: The `{key}` option is experimental and will be renamed or removed in a future release."
        ))
        .collect();
    add_flow_defaults(&mut options);
    let config = serde_path_to_error::deserialize(Value::Object(options)).map_err(|error| {
        let path: Vec<String> = error
            .path()
            .iter()
            // Only object keys, since that's all a location can point at,
            // and only up to the first segment which isn't one, so the path
            // never names a member it didn't reach.
            .map_while(|segment| match segment {
                serde_path_to_error::Segment::Map { key } => Some(key.clone()),
                _ => None,
            })
            .collect();
        ConfigError {
            // An option the schema doesn't have is a mistake in the key,
            // which `deny_unknown_fields` is what rejected. Every other
            // error is about the value an option is set to.
            part: match path.first() {
                Some(key) if schema.as_value()["properties"][key].is_null() => Part::Key,
                _ => Part::Value,
            },
            path,
            // `{error}` leads with the path, as in `tsSchema: invalid type`, so
            // the message names the option even where it has no location.
            message: format!("Invalid Grats config: {error}"),
        }
    })?;
    check_compatibility(&config)?;
    Ok(ValidatedConfig { config, warnings })
}

/// Fills in the defaults which differ in a Flow project, for the options
/// which `options` doesn't set, so they're read like the options it does. A
/// header set to `null` is still omitted.
fn add_flow_defaults(options: &mut serde_json::Map<String, Value>) {
    if options.get("language").and_then(Value::as_str) != Some("flow") {
        return;
    }
    let defaults = [
        ("tsSchema", FLOW_TS_SCHEMA),
        ("tsSchemaHeader", FLOW_TS_SCHEMA_HEADER),
        ("tsClientEnumsHeader", FLOW_TS_CLIENT_ENUMS_HEADER),
    ];
    for (key, default) in defaults {
        options
            .entry(key)
            .or_insert_with(|| Value::String(default.to_string()));
    }
}

/// Checks for options which conflict with `language` or `moduleSystem`.
fn check_compatibility(config: &GratsConfig) -> Result<(), ConfigError> {
    let error = |key: &str, message: String| ConfigError {
        path: vec![key.to_string()],
        part: Part::Value,
        message: format!("Invalid Grats config: {message}"),
    };
    // Builds without the `flow` feature, such as the WebAssembly build, leave
    // out Flow's parser.
    #[cfg(not(feature = "flow"))]
    if config.language == Language::Flow {
        return Err(error(
            "language",
            "This build of Grats can't read Flow, so `language` can't be `\"flow\"`.".to_string(),
        ));
    }
    if config.language == Language::Flow {
        let outputs = [
            ("tsSchema", Some(&config.ts_schema)),
            ("tsClientEnums", config.ts_client_enums.as_ref()),
        ];
        for (key, path) in outputs {
            if let Some(path) = path
                && TS_EXTENSIONS
                    .iter()
                    .any(|extension| path.ends_with(extension))
            {
                return Err(error(
                    key,
                    format!(
                        "`{key}` is a TypeScript file, but `language` is `\"flow\"`, so Grats writes it as JavaScript with Flow types. Give it a `.js` extension."
                    ),
                ));
            }
        }
    }
    if config.module_system == ModuleSystem::Haste
        && !config.import_module_specifier_ending.is_empty()
    {
        return Err(error(
            "importModuleSpecifierEnding",
            "`importModuleSpecifierEnding` can't be set when `moduleSystem` is `\"haste\"`, since Grats imports modules by their names.".to_string(),
        ));
    }
    Ok(())
}
