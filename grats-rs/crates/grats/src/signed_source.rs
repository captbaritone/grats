//! Signs generated files the way the `signedsource` npm package and Relay's
//! compiler do, so tools which check SignedSource signatures can tell a
//! generated file from one which was edited by hand.
//!
//! The marker is spelled with `\x40` so this file isn't itself marked as
//! generated.

/// The token which signing replaces with the file's hash.
const TOKEN: &str = "<<SignedSource::*O*zOeWoEQle#+L!plEphiEmie\x40IsG>>";

/// Prepends a comment holding the signing token to `contents`, after its
/// hashbang if it has one, and replaces the token with the MD5 hash of the
/// result, as `signFile` does. `line_comment` starts a comment which ends at
/// the end of the line.
pub fn sign(contents: &str, line_comment: &str) -> String {
    // A hashbang is only valid on the first line.
    let hashbang_end = if contents.starts_with("#!") {
        contents.find('\n').map_or(0, |newline| newline + 1)
    } else {
        0
    };
    let (hashbang, rest) = contents.split_at(hashbang_end);
    let unsigned = format!("{hashbang}{line_comment} \x40generated {TOKEN}\n{rest}");
    let hash = format!("{:x}", md5::compute(&unsigned));
    unsigned.replacen(TOKEN, &format!("SignedSource<<{hash}>>"), 1)
}

#[cfg(test)]
mod tests {
    use super::sign;

    #[test]
    fn matches_the_signedsource_package() {
        // What version 2.0.0 of the npm package returns for
        // `signFile("# " + getSigningToken() + "\ntype Query\n")`.
        assert_eq!(
            sign("type Query\n", "#"),
            "# \x40generated SignedSource<<5e6739e445bceceab42981b6afbaa4bc>>\ntype Query\n"
        );
    }

    #[test]
    fn keeps_a_hashbang_first() {
        let signed = sign("#!/usr/bin/env node\nexport {};\n", "//");
        assert!(signed.starts_with("#!/usr/bin/env node\n// \x40generated SignedSource<<"));
    }
}
