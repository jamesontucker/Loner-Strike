//! The plugin compiler's (amxxpc) errors and warnings, read from its output and put in
//! plain words, with the line they're on.

use crate::i18n::Msg;
use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

/// (Serialized by hand: `plain_key` / `plain_args` go beside the plain words; 1.2, i18n.rs key_of.)
#[derive(Debug, Clone, PartialEq)]
pub struct Diag {
    /// the file's name ("myplugin.sma", "loner.inc")
    pub file: String,
    /// in the file that was compiled (not one of its includes)
    pub in_source: bool,
    pub line: u32,
    pub end_line: u32,
    /// error, warning or fatal
    pub severity: &'static str,
    pub code: u32,
    /// the compiler's words
    pub message: String,
    /// what it means, in plain words
    pub plain: String,
}

impl Serialize for Diag {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("file", &self.file)?;
        m.serialize_entry("inSource", &self.in_source)?;
        m.serialize_entry("line", &self.line)?;
        m.serialize_entry("endLine", &self.end_line)?;
        m.serialize_entry("severity", self.severity)?;
        m.serialize_entry("code", &self.code)?;
        m.serialize_entry("message", &self.message)?;
        crate::i18n::put_text(&mut m, "plain", &self.plain)?;
        m.end()
    }
}

fn line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(.+?)\((\d+)(?:\s*--\s*(\d+))?\)\s*:\s*(fatal error|error|warning)\s+(\d+)\s*:\s*(.*)$").unwrap())
}

/// The file name at the end of a path, whichever slashes it uses (under Wine the compiler
/// prints `Z:\Users\...\x.sma` or mixes them: `/Users/.../include\loner.inc`).
pub fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Every error and warning in the compiler's output, in order. `source` is the compiled
/// file's name.
pub fn parse(output: &str, source: &str) -> Vec<Diag> {
    let mut out = Vec::new();
    for raw in output.lines() {
        let Some(c) = line_re().captures(raw.trim()) else { continue };
        let file = base_name(c[1].trim()).to_string();
        let line: u32 = c[2].parse().unwrap_or(0);
        let end_line: u32 = c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(line);
        let severity = match &c[4] {
            "fatal error" => "fatal",
            "error" => "error",
            _ => "warning",
        };
        let code: u32 = c[5].parse().unwrap_or(0);
        let message = c[6].trim().to_string();
        let plain = plain(code, &message);
        // a range "(10 -- 12)" points at the end of a statement; its start is more useful
        let (line, end_line) = (line.min(end_line), line.max(end_line));
        out.push(Diag { in_source: file.eq_ignore_ascii_case(source), file, line, end_line, severity, code, message, plain });
    }
    out
}

/// The first "quoted" word in a message.
fn quoted(msg: &str) -> Option<&str> {
    let a = msg.find('"')?;
    let b = msg[a + 1..].find('"')?;
    Some(&msg[a + 1..a + 1 + b])
}

/// What an error or warning means, in plain words.
pub fn plain(code: u32, msg: &str) -> String {
    let q = quoted(msg);
    // a message about a name (in curly quotes), or its own wording when the compiler gave none
    let named = |with: Msg, without: Msg| match q {
        Some(n) => with.arg("name", n).en(),
        None => without.en(),
    };
    match code {
        1 => {
            // expected token: "X", but found "Y"
            let found = msg.rsplit_once("found").map(|(_, f)| f.trim().trim_matches('"').to_string()).unwrap_or_default();
            match (q, found.is_empty()) {
                (Some(exp), true) => Msg::new("plugins.diag.c1Expected", "Something is missing here: the compiler expected “{{expected}}”. Often it's a ; ) or } on this line or the one before.").arg("expected", exp).en(),
                (Some(exp), false) => Msg::new("plugins.diag.c1ExpectedFound", "Something is missing here: the compiler expected “{{expected}}” but found “{{found}}”. Often it's a ; ) or } on this line or the one before.").arg("expected", exp).arg("found", &found).en(),
                (None, true) => Msg::new("plugins.diag.c1Missing", "Something is missing here. Often it's a ; ) or } on this line or the one before.").en(),
                (None, false) => Msg::new("plugins.diag.c1Found", "Something is missing here: the compiler found “{{found}}”. Often it's a ; ) or } on this line or the one before.").arg("found", &found).en(),
            }
        }
        2 => Msg::new("plugins.diag.c2Case", "Only a variable or a value can go after “case”; this one is something else.").en(),
        4 => named(
            Msg::new("plugins.diag.c4NoBody", "The function “{{name}}” is declared but has no body. Add one, or remove the line."),
            Msg::new("plugins.diag.c4NoBodyUnnamed", "This function is declared but has no body. Add one, or remove the line."),
        ),
        8 => Msg::new("plugins.diag.c8Fixed", "This must be a fixed value (a number or a #define), not a variable.").en(),
        9 => Msg::new("plugins.diag.c9ArraySize", "An array needs a size here: put a number between the [ ].").en(),
        10 => Msg::new("plugins.diag.c10NotUnderstood", "The compiler didn't understand this line as a function or a declaration. Look for a missing ( or a stray word, often just above.").en(),
        12 => Msg::new("plugins.diag.c12OutsideFunction", "This needs to be inside a function's body ({ ... }).").en(),
        17 => named(
            Msg::new("plugins.diag.c17NotDefined", "“{{name}}” isn't defined anywhere. Check the spelling (names are case-sensitive), or add the #include that has it."),
            Msg::new("plugins.diag.c17NotDefinedUnnamed", "This name isn't defined anywhere. Check the spelling (names are case-sensitive), or add the #include that has it."),
        ),
        20 => named(
            Msg::new("plugins.diag.c20BadName", "“{{name}}” isn't a valid name. Names start with a letter or _ and use only letters, numbers and _."),
            Msg::new("plugins.diag.c20BadNameUnnamed", "This isn't a valid name. Names start with a letter or _ and use only letters, numbers and _."),
        ),
        21 => named(
            Msg::new("plugins.diag.c21AlreadyDefined", "“{{name}}” is already defined. Give one of them another name."),
            Msg::new("plugins.diag.c21AlreadyDefinedUnnamed", "This name is already defined. Give one of them another name."),
        ),
        22 => Msg::new("plugins.diag.c22NotChangeable", "The left side of = must be a variable you can change.").en(),
        25 => named(
            Msg::new("plugins.diag.c25Mismatch", "The function “{{name}}” is defined differently from its declaration (forward or native). Make the parameters match."),
            Msg::new("plugins.diag.c25MismatchUnnamed", "This function is defined differently from its declaration (forward or native). Make the parameters match."),
        ),
        27 => Msg::new("plugins.diag.c27BadChar", "That character constant is invalid: use one character between ' ', like 'a'.").en(),
        28 => named(
            Msg::new("plugins.diag.c28NotArray", "“{{name}}” isn't an array (or has fewer dimensions), so it can't take [ ] here."),
            Msg::new("plugins.diag.c28NotArrayUnnamed", "This isn't an array (or has fewer dimensions), so it can't take [ ] here."),
        ),
        29 => Msg::new("plugins.diag.c29BadExpression", "The compiler couldn't read this expression. Look for a missing value, operator or bracket.").en(),
        32 => Msg::new("plugins.diag.c32OutOfBounds", "An array index is out of bounds: the number between [ ] is too big for the array's size.").en(),
        // (the compiler says "-unknown-" for a value with no name, like "a" in new x = "a")
        33 if q == Some("-unknown-") => Msg::new("plugins.diag.c33ArrayValue", "This value is an array (text in quotes is one), so a plain variable can't hold it. Make the variable an array, like new x[32], and copy the text in with copy(x, charsmax(x), \"text\").").en(),
        33 => named(
            Msg::new("plugins.diag.c33IsArray", "“{{name}}” is an array: use one element ({{name}}[0]), or pass the whole array to a function that takes one."),
            Msg::new("plugins.diag.c33IsArrayUnnamed", "This is an array: use one element (x[0]), or pass the whole array to a function that takes one."),
        ),
        34 => Msg::new("plugins.diag.c34Defaults", "Only the last parameters of a function can have default values.").en(),
        35 => Msg::new("plugins.diag.c35WrongType", "A value passed to this function has the wrong type, e.g. a number where text (an array) is expected, or the other way round.").en(),
        36 => Msg::new("plugins.diag.c36Empty", "There's an empty statement here (a stray ;).").en(),
        37 => Msg::new("plugins.diag.c37Unclosed", "A text (string) isn't closed: add the closing \".").en(),
        39 => Msg::new("plugins.diag.c39NoValue", "This constant symbol has no value given.").en(),
        40 => Msg::new("plugins.diag.c40SameCase", "Two case labels in this switch have the same value.").en(),
        44 => Msg::new("plugins.diag.c44Defaults", "A switch can have only one default.").en(),
        46 => Msg::new("plugins.diag.c46UnknownSize", "This array's size is unknown here: give it a size.").en(),
        47 => Msg::new("plugins.diag.c47SizeMismatch", "The arrays' sizes don't match: the one being copied into is too small, or they're different lengths.").en(),
        48 => Msg::new("plugins.diag.c48Dimensions", "The arrays have different numbers of dimensions.").en(),
        52 => Msg::new("plugins.diag.c52SizeUnknown", "This array's size can't be worked out from its values here.").en(),
        54 => Msg::new("plugins.diag.c54Brace", "A } doesn't match: there's an extra one, or one is missing above.").en(),
        55 => Msg::new("plugins.diag.c55NoHeader", "A function's body starts without its header (the line before is probably missing its name or ( ).").en(),
        67 => named(
            Msg::new("plugins.diag.c67NeedsValue", "“{{name}}” needs a value: a variable with & or an array can't be left empty."),
            Msg::new("plugins.diag.c67NeedsValueUnnamed", "This needs a value: a variable with & or an array can't be left empty."),
        ),
        75 => Msg::new("plugins.diag.c75TooLong", "The text is longer than the array can hold.").en(),
        76 => Msg::new("plugins.diag.c76Preprocessor", "A preprocessor line (#...) has a syntax error.").en(),
        77 => Msg::new("plugins.diag.c77BadDefine", "A #define here is malformed.").en(),
        88 => Msg::new("plugins.diag.c88ArgCount", "The number of values passed doesn't match what the function takes. Check its parameters (hover the name to see them).").en(),
        90 => Msg::new("plugins.diag.c90ReturnArray", "A public function can't return an array.").en(),
        92 | 100 => match q {
            Some(f) => Msg::new("plugins.diag.c100NoInclude", "Couldn't find the include “{{file}}”. Check the name, or put {{file}}.inc next to your plugin or in the game's include folder.").arg("file", f).en(),
            None => Msg::new("plugins.diag.c100CantRead", "Couldn't read a file the plugin includes.").en(),
        },
        101 | 102 => Msg::new("plugins.diag.c101StrayChar", "There's a stray character the compiler doesn't understand here.").en(),
        103 => Msg::new("plugins.diag.c103Nesting", "Too much nesting or recursion: simplify this part.").en(),
        104 => Msg::new("plugins.diag.c104NoEndif", "An #if has no matching #endif.").en(),
        200 => named(
            Msg::new("plugins.diag.c200LongName", "“{{name}}” is longer than 31 characters and gets cut. Use a shorter name."),
            Msg::new("plugins.diag.c200LongNameUnnamed", "This name is longer than 31 characters and gets cut. Use a shorter name."),
        ),
        201 => Msg::new("plugins.diag.c201Redefinition", "This #if section contains a redefinition.").en(),
        202 => Msg::new("plugins.diag.c202ArgCount", "The number of values passed doesn't match what the function takes.").en(),
        203 => named(
            Msg::new("plugins.diag.c203Unused", "“{{name}}” is never used. Remove it, or use it."),
            Msg::new("plugins.diag.c203UnusedUnnamed", "This is never used. Remove it, or use it."),
        ),
        204 => named(
            Msg::new("plugins.diag.c204UnusedValue", "“{{name}}” gets a value that's never used. Remove it, or use it."),
            Msg::new("plugins.diag.c204UnusedValueUnnamed", "This gets a value that's never used. Remove it, or use it."),
        ),
        205 => Msg::new("plugins.diag.c205NeverRuns", "This code can never run (its condition is always false).").en(),
        206 => Msg::new("plugins.diag.c206AlwaysSame", "This test is always true or always false.").en(),
        208 => named(
            Msg::new("plugins.diag.c208UsedBefore", "“{{name}}” is used before it's defined, and it returns a tagged value. Move it above where it's used."),
            Msg::new("plugins.diag.c208UsedBeforeUnnamed", "This function is used before it's defined, and it returns a tagged value. Move it above where it's used."),
        ),
        209 => named(
            Msg::new("plugins.diag.c209NoReturn", "The function “{{name}}” should return a value on every path: add a return at the end."),
            Msg::new("plugins.diag.c209NoReturnUnnamed", "This function should return a value on every path: add a return at the end."),
        ),
        211 => Msg::new("plugins.diag.c211Assignment", "Possibly an unintended assignment: a single = in a test sets a value. Use == to compare.").en(),
        213 => Msg::new("plugins.diag.c213TagMismatch", "The value's type (tag) doesn't match: a Float where a whole number is expected, or the other way round. Use float() or floatround(), or the right tag.").en(),
        214 => named(
            Msg::new("plugins.diag.c214CouldBeConst", "“{{name}}” could be const: it's an array the function never changes."),
            Msg::new("plugins.diag.c214CouldBeConstUnnamed", "This could be const: it's an array the function never changes."),
        ),
        215 => Msg::new("plugins.diag.c215NoEffect", "This expression has no effect: it calculates something and throws it away.").en(),
        216 => Msg::new("plugins.diag.c216NestedComment", "A comment is nested inside another comment.").en(),
        217 => Msg::new("plugins.diag.c217Indentation", "Loose indentation: this line's indentation is mixed or off. It works; tidy the tabs and spaces to silence it.").en(),
        218 => Msg::new("plugins.diag.c218Prototype", "The old-style prototype here is missing a ;.").en(),
        219 => named(
            Msg::new("plugins.diag.c219Shadows", "A local variable “{{name}}” has the same name as one outside it, and hides it. Rename one."),
            Msg::new("plugins.diag.c219ShadowsUnnamed", "A local variable has the same name as one outside it, and hides it. Rename one."),
        ),
        220 => Msg::new("plugins.diag.c220TagLost", "This value has a tag but goes into a parameter without one.").en(),
        225 => Msg::new("plugins.diag.c225Unreachable", "This code can never be reached (it's after a return, break or continue).").en(),
        226 => Msg::new("plugins.diag.c226SelfAssign", "A variable is assigned to itself.").en(),
        232 => Msg::new("plugins.diag.c232FloatCut", "A float value is used where a whole number is expected; it's cut to a whole number.").en(),
        233 => named(
            Msg::new("plugins.diag.c233Deprecated", "“{{name}}” is deprecated: it still works but may go away. Hover it to see what to use instead."),
            Msg::new("plugins.diag.c233DeprecatedUnnamed", "This is deprecated: it still works but may go away. Hover it to see what to use instead."),
        ),
        234 => named(
            Msg::new("plugins.diag.c234Deprecated", "“{{name}}” is deprecated: hover it to see what to use instead."),
            Msg::new("plugins.diag.c234DeprecatedUnnamed", "This is deprecated: hover it to see what to use instead."),
        ),
        235 => named(
            Msg::new("plugins.diag.c235NoForward", "The public function “{{name}}” has no forward declaration. Check the spelling of the forward's name (e.g. plugin_init, client_putinserver)."),
            Msg::new("plugins.diag.c235NoForwardUnnamed", "This public function has no forward declaration. Check the spelling of the forward's name (e.g. plugin_init, client_putinserver)."),
        ),
        _ => String::new(),
    }
}

/// A short line for a compile that didn't finish, from the output when nothing parsed.
pub fn summary(output: &str) -> String {
    let t = output.trim();
    if t.is_empty() {
        return Msg::new("plugins.diag.noReason", "The compiler gave no reason.").en();
    }
    let from = t.char_indices().rev().nth(299).map(|(i, _)| i).unwrap_or(0);
    t[from..].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAD: &str = include_str!("../testdata/amxxpc/bad.txt");
    const OK: &str = include_str!("../testdata/amxxpc/ok.txt");
    const FATAL: &str = include_str!("../testdata/amxxpc/fatal.txt");
    const INCLUDE: &str = include_str!("../testdata/amxxpc/include.txt");

    #[test]
    fn unnamed_array_value() {
        let p = plain(33, "array must be indexed (variable \"-unknown-\")");
        assert!(!p.contains("unknown") && p.contains("This value is an array") && p.contains("copy("), "{p}");
        assert!(plain(33, "array must be indexed (variable \"names\")").contains("names[0]"));
    }

    #[test]
    fn errors_and_warnings() {
        let d = parse(BAD, "bad.sma");
        assert_eq!(d.len(), 3, "{d:?}");
        assert_eq!((d[0].severity, d[0].code, d[0].line, d[0].in_source), ("error", 17, 6, true));
        assert_eq!(d[0].file, "bad.sma");
        assert!(d[0].plain.contains("\u{201c}undefined_func\u{201d} isn't defined"), "{}", d[0].plain);
        assert_eq!((d[1].severity, d[1].code), ("warning", 204));
        assert!(d[1].plain.contains("\u{201c}x\u{201d}"));
        assert_eq!((d[2].code, d[2].line), (203, 3));
    }

    #[test]
    fn warnings_only_and_done() {
        let d = parse(OK, "ok.sma");
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].severity, d[0].line), ("warning", 5));
        assert!(OK.contains("Done."));
    }

    #[test]
    fn fatal_missing_include() {
        let d = parse(FATAL, "fatal.sma");
        assert_eq!((d[0].severity, d[0].code), ("fatal", 100));
        assert!(d[0].plain.contains("\u{201c}nothere\u{201d}"), "{}", d[0].plain);
    }

    #[test]
    fn error_in_an_include_and_ranges() {
        let d = parse(INCLUDE, "min.sma");
        assert_eq!(d[0].file, "loner.inc");
        assert!(!d[0].in_source);
        assert_eq!(d[0].code, 88);
        assert_eq!((d[1].line, d[1].end_line, d[1].in_source), (10, 12, true));
        assert_eq!(d[1].code, 1);
        assert!(d[1].plain.contains("\u{201c};\u{201d} but found \u{201c}}\u{201d}") || d[1].plain.contains("expected"), "{}", d[1].plain);
    }

    #[test]
    fn names_from_any_path() {
        assert_eq!(base_name(r"Z:\a\b\x.sma"), "x.sma");
        assert_eq!(base_name("/a/b/include\\loner.inc"), "loner.inc");
        assert_eq!(base_name("x.sma"), "x.sma");
        // every code we explain says something
        for code in [1, 17, 21, 29, 33, 35, 88, 100, 203, 204, 209, 211, 213, 217, 225, 235] {
            assert!(!plain(code, "symbol \"a\"").is_empty(), "{code}");
        }
    }
}
