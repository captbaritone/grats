//! Haste, a module system in which modules import each other by globally
//! unique names rather than by paths. As with Relay's compiler, a module's
//! name is its file's name without its extension, so `import {User} from
//! "User"` imports `User.js`, wherever it is.
//!
//! Only the project's own files have names: `include` and `files` in
//! `tsconfig.json` decide which modules exist. If two files have the same
//! name, which Flow reports as a duplicate module provider, the first wins.
//! A name which no file has, such as a package's, resolves as in Node.

/// The name of the module at `path`: its file's name without its extension,
/// such as `User` for `/www/User.js`, or `User.react` for
/// `/www/User.react.js`.
pub fn module_name(path: &str) -> &str {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    match file_name.rfind('.') {
        Some(0) | None => file_name,
        Some(dot) => &file_name[..dot],
    }
}

/// Whether `specifier` names a module, rather than a path.
pub fn is_module_name(specifier: &str) -> bool {
    !specifier.starts_with(['.', '/'])
}

#[cfg(test)]
mod tests {
    use super::module_name;

    #[test]
    fn names_modules_for_their_files() {
        for (path, name) in [
            ("/www/User.js", "User"),
            ("/www/User.react.js", "User.react"),
            ("/www/.eslintrc", ".eslintrc"),
            ("User", "User"),
        ] {
            assert_eq!(module_name(path), name);
        }
    }
}
