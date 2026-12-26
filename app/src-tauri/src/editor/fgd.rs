//! Entity definitions (the FGD format Hammer, J.A.C.K. and TrenchBroom read): which keys an
//! entity has, their types, choices, flags and help, so the inspector can show real controls.
//! The editor ships its own Counter-Strike definitions (`cstrike.fgd`, written for
//! Loner-Strike: no Valve or third-party FGD text is copied); the parser reads any standard
//! FGD, so a mapper's own file can be used too. Never panics; errors name the line.

use serde::Serialize;
use std::collections::HashMap;

/// Our Counter-Strike 1.6 entity definitions.
pub const CSTRIKE_FGD: &str = include_str!("cstrike.fgd");
/// More definition files read after ours (they can use our base classes), e.g. the game mode
/// components: add `include_str!("lonerstrike.fgd")` here when it lands.
pub const EXTRA_FGDS: &[&str] = &[include_str!("lonerstrike.fgd"), COMPILER_FGD];
/// 2.0 (editor parity): the map compiler's own entities (func_detail, info_texlights, ...),
/// each checked against the bundled SDHLT's programs.
pub const COMPILER_FGD: &str = include_str!("compiler.fgd");

/// Every definition the editor ships, as one FGD text.
pub fn shipped() -> String {
    let mut t = CSTRIKE_FGD.to_string();
    for x in EXTRA_FGDS {
        t.push('\n');
        t.push_str(x);
    }
    t
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Flag {
    pub bit: u32,
    pub label: String,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Key {
    pub name: String,
    /// string, integer, float, choices, flags, color255, color1, target_source,
    /// target_destination, studio, sprite, sound, decal, angle, ...
    #[serde(rename = "type")]
    pub kind: String,
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub default: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub help: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<Flag>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Class {
    pub name: String,
    /// "point", "solid" or "base"
    pub kind: String,
    pub description: String,
    /// Box size for point entities (min, max), when given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[f64; 6]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
    /// Keys, with every base class's keys first.
    pub keys: Vec<Key>,
    /// 2.0 (editor parity): the FGD's display helpers. `studio("models/x.mdl")` draws that
    /// model, `sprite("sprites/x.spr")` that sprite, `iconsprite(..)` an icon in place of the
    /// box; an empty path (`studio()`, `sprite()`) means the entity's own `model` key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iconsprite: Option<String>,
}

/// A display helper's path, when it's one the editor may load: relative, no `..`, the right
/// kind of file (`ext`), or empty (the entity's own model key).
fn helper_path(args: &[String], ext: &str) -> Option<String> {
    let Some(a) = args.first() else { return Some(String::new()) };
    let a = a.trim().replace('\\', "/");
    let a = a.trim_start_matches('/').to_string();
    let ok = a.len() <= 200 && !a.contains("..") && !a.contains(':') && a.to_ascii_lowercase().ends_with(ext);
    ok.then_some(a)
}

// ---- lexer ------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(String),
    Str(String),
    Punct(char),
}

fn lex(text: &str) -> Result<Vec<(Tok, usize)>, String> {
    let mut out = Vec::new();
    let b: Vec<char> = text.chars().collect();
    let (mut i, mut line) = (0usize, 1usize);
    while i < b.len() {
        let c = b[i];
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '"' {
            let start = line;
            let mut s = String::new();
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\n' {
                    line += 1;
                }
                s.push(b[i]);
                i += 1;
            }
            if i >= b.len() {
                return Err(crate::i18n::Msg::new("editor.fgd.lineAQuoteIsNever", "Line {{start}}: a quote is never closed.").arg("start", &start).en());
            }
            i += 1;
            out.push((Tok::Str(s), start));
        } else if "[](),:=+@".contains(c) {
            out.push((Tok::Punct(c), line));
            i += 1;
        } else {
            let mut s = String::new();
            while i < b.len() && !b[i].is_whitespace() && !"[](),:=+\"".contains(b[i]) {
                s.push(b[i]);
                i += 1;
            }
            out.push((Tok::Word(s), line));
        }
        if out.len() > 2_000_000 {
            return Err(crate::i18n::Msg::new("editor.fgd.entityDefinitionFileToo", "That entity definition file is too big.").en().into());
        }
    }
    Ok(out)
}

struct P {
    t: Vec<(Tok, usize)>,
    i: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i).map(|x| &x.0)
    }
    fn line(&self) -> usize {
        self.t.get(self.i).or(self.t.last()).map_or(0, |x| x.1)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.i).map(|x| x.0.clone());
        self.i += 1;
        t
    }
    fn is(&self, c: char) -> bool {
        self.peek() == Some(&Tok::Punct(c))
    }
    fn eat(&mut self, c: char) -> bool {
        let y = self.is(c);
        if y {
            self.i += 1;
        }
        y
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(crate::i18n::Msg::new("editor.fgd.lineExpected", "Line {{line}}: expected \"{{expected}}\".").arg("line", &self.line()).arg("expected", &c).en())
        }
    }
    /// A string, with `"a" + "b"` joined.
    fn string(&mut self) -> Result<String, String> {
        let mut s = match self.next() {
            Some(Tok::Str(s)) => s,
            _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedTextQuotes", "Line {{line}}: expected some text in quotes.").arg("line", &self.line()).en()),
        };
        while self.is('+') {
            self.i += 1;
            match self.next() {
                Some(Tok::Str(x)) => s.push_str(&x),
                _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedTextAfter", "Line {{line}}: expected text after \"+\".").arg("line", &self.line()).en()),
            }
        }
        Ok(s)
    }
    /// A default value: a word, a number (maybe negative) or a string.
    fn value(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(s),
            Some(Tok::Word(w)) => Ok(w),
            _ => Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAValue", "Line {{line}}: expected a value.").arg("line", &self.line()).en()),
        }
    }
    /// Skip a balanced `( ... )`.
    fn skip_parens(&mut self) -> Result<Vec<String>, String> {
        self.expect('(')?;
        let mut depth = 1;
        let mut words = Vec::new();
        while depth > 0 {
            match self.next() {
                Some(Tok::Punct('(')) => depth += 1,
                Some(Tok::Punct(')')) => depth -= 1,
                Some(Tok::Word(w)) | Some(Tok::Str(w)) => words.push(w),
                Some(_) => {}
                None => return Err(crate::i18n::Msg::new("editor.fgd.aBracketIsNeverClosed", "A bracket is never closed.").en().into()),
            }
        }
        Ok(words)
    }
}

// ---- parser -----------------------------------------------------------------------------

struct Raw {
    class: Class,
    bases: Vec<String>,
}

fn parse_key(p: &mut P, name: String) -> Result<Key, String> {
    p.expect('(')?;
    let kind = match p.next() {
        Some(Tok::Word(w)) => w.to_ascii_lowercase(),
        _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedTheKeysType", "Line {{line}}: expected the key's type.").arg("line", &p.line()).en()),
    };
    p.expect(')')?;
    // some FGDs mark keys `readonly` or `report` after the type
    while let Some(Tok::Word(w)) = p.peek() {
        if matches!(w.as_str(), "readonly" | "report") {
            p.i += 1;
        } else {
            break;
        }
    }
    let mut k = Key { name, kind, label: String::new(), default: String::new(), help: String::new(), choices: vec![], flags: vec![] };
    if p.eat(':') {
        if matches!(p.peek(), Some(Tok::Str(_))) {
            k.label = p.string()?;
        }
        if p.eat(':') {
            if !p.is(':') && !p.is('=') && !matches!(p.peek(), Some(Tok::Punct(_))) {
                k.default = p.value()?;
            }
            if p.eat(':') && matches!(p.peek(), Some(Tok::Str(_))) {
                k.help = p.string()?;
            }
        }
    }
    if p.eat('=') {
        p.expect('[')?;
        while !p.eat(']') {
            let v = p.value()?;
            p.expect(':')?;
            let label = p.string()?;
            if k.kind == "flags" {
                let mut on = false;
                if p.eat(':') {
                    on = p.value()? != "0";
                }
                if p.eat(':') {
                    let _ = p.string();
                }
                let bit = v.parse::<u32>().map_err(|_| crate::i18n::Msg::new("editor.fgd.lineFlagMustNumber", "Line {{line}}: a flag must be a number.").arg("line", &p.line()).en())?;
                k.flags.push(Flag { bit, label, on });
            } else {
                if p.eat(':') {
                    let _ = p.string();
                }
                k.choices.push(Choice { value: v, label });
            }
            if p.i > p.t.len() {
                return Err(crate::i18n::Msg::new("editor.fgd.listChoicesNeverClosed", "A list of choices is never closed.").en().into());
            }
        }
    }
    if k.label.is_empty() {
        k.label = k.name.clone();
    }
    Ok(k)
}

fn nums(words: &[String]) -> Vec<f64> {
    words.iter().filter_map(|w| w.parse::<f64>().ok()).collect()
}

fn parse_class(p: &mut P, kind: &str) -> Result<Raw, String> {
    let mut bases = Vec::new();
    let (mut size, mut color) = (None, None);
    let (mut studio, mut sprite, mut iconsprite) = (None, None, None);
    // attributes up to "="
    loop {
        match p.peek() {
            Some(Tok::Punct('=')) => {
                p.i += 1;
                break;
            }
            Some(Tok::Word(_)) => {
                let Some(Tok::Word(w)) = p.next() else { unreachable!() };
                if p.is('(') {
                    let args = p.skip_parens()?;
                    match w.to_ascii_lowercase().as_str() {
                        "base" => bases.extend(args),
                        "size" => {
                            let n = nums(&args);
                            size = match n.len() {
                                6 => Some([n[0], n[1], n[2], n[3], n[4], n[5]]),
                                3 => Some([-n[0] / 2.0, -n[1] / 2.0, -n[2] / 2.0, n[0] / 2.0, n[1] / 2.0, n[2] / 2.0]),
                                _ => None,
                            }
                        }
                        "color" => {
                            let n = nums(&args);
                            if n.len() == 3 {
                                color = Some([n[0] as u8, n[1] as u8, n[2] as u8]);
                            }
                        }
                        "studio" => studio = helper_path(&args, ".mdl"),
                        "sprite" => sprite = helper_path(&args, ".spr"),
                        "iconsprite" => iconsprite = helper_path(&args, ".spr").filter(|p| !p.is_empty()),
                        _ => {}
                    }
                }
            }
            _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAndAClass", "Line {{line}}: expected \"=\" and a class name.").arg("line", &p.line()).en()),
        }
    }
    let name = match p.next() {
        Some(Tok::Word(w)) => w,
        _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAClassName", "Line {{line}}: expected a class name.").arg("line", &p.line()).en()),
    };
    let mut description = String::new();
    if p.eat(':') {
        description = p.string()?;
    }
    p.expect('[')?;
    let mut keys = Vec::new();
    while !p.eat(']') {
        match p.next() {
            Some(Tok::Word(k)) => keys.push(parse_key(p, k)?),
            None => return Err(crate::i18n::Msg::new("editor.fgd.keysNeverClosed", "{{name}}: its list of keys is never closed.").arg("name", &name).en()),
            _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAKeyName", "Line {{line}}: expected a key name.").arg("line", &p.line()).en()),
        }
    }
    Ok(Raw { class: Class { name, kind: kind.into(), description, size, color, keys, studio, sprite, iconsprite }, bases })
}

/// Read an FGD. Base classes are folded in (their keys first, a class's own key wins);
/// base classes themselves aren't returned. Classes come back sorted by name.
pub fn parse(text: &str) -> Result<Vec<Class>, String> {
    let mut p = P { t: lex(text)?, i: 0 };
    let mut raw: Vec<Raw> = Vec::new();
    while p.peek().is_some() {
        if !p.eat('@') {
            return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAnClass", "Line {{line}}: expected an @ class.").arg("line", &p.line()).en());
        }
        let what = match p.next() {
            Some(Tok::Word(w)) => w.to_ascii_lowercase(),
            _ => return Err(crate::i18n::Msg::new("editor.fgd.lineExpectedAClassType", "Line {{line}}: expected a class type after @.").arg("line", &p.line()).en()),
        };
        match what.as_str() {
            "baseclass" => raw.push(parse_class(&mut p, "base")?),
            "pointclass" | "npcclass" | "keyframeclass" | "moveclass" | "filterclass" => raw.push(parse_class(&mut p, "point")?),
            "solidclass" => raw.push(parse_class(&mut p, "solid")?),
            // @include, @mapsize and the like: skip their arguments
            _ => {
                if p.is('(') {
                    p.skip_parens()?;
                } else if matches!(p.peek(), Some(Tok::Str(_))) {
                    p.next();
                }
            }
        }
    }
    let by_name: HashMap<String, usize> = raw.iter().enumerate().map(|(i, r)| (r.class.name.to_ascii_lowercase(), i)).collect();
    fn resolve(i: usize, raw: &[Raw], by_name: &HashMap<String, usize>, depth: usize, out: &mut Vec<Key>, size: &mut Option<[f64; 6]>, color: &mut Option<[u8; 3]>) {
        if depth > 16 {
            return;
        }
        for b in &raw[i].bases {
            if let Some(&j) = by_name.get(&b.to_ascii_lowercase()) {
                resolve(j, raw, by_name, depth + 1, out, size, color);
            }
        }
        for k in &raw[i].class.keys {
            match out.iter_mut().find(|x| x.name == k.name) {
                Some(x) => *x = k.clone(),
                None => out.push(k.clone()),
            }
        }
        if raw[i].class.size.is_some() {
            *size = raw[i].class.size;
        }
        if raw[i].class.color.is_some() {
            *color = raw[i].class.color;
        }
    }
    let mut out: Vec<Class> = Vec::new();
    for (i, r) in raw.iter().enumerate() {
        if r.class.kind == "base" {
            continue;
        }
        let (mut keys, mut size, mut color) = (Vec::new(), None, None);
        resolve(i, &raw, &by_name, 0, &mut keys, &mut size, &mut color);
        // (display helpers come from the class itself, else from its bases, nearest first)
        let mut c = Class { keys, size, color, ..r.class.clone() };
        let mut todo: Vec<(usize, usize)> = r.bases.iter().filter_map(|b| by_name.get(&b.to_ascii_lowercase()).map(|&j| (j, 1))).collect();
        while let Some((j, depth)) = (!todo.is_empty()).then(|| todo.remove(0)) {
            let b = &raw[j].class;
            c.studio = c.studio.take().or_else(|| b.studio.clone());
            c.sprite = c.sprite.take().or_else(|| b.sprite.clone());
            c.iconsprite = c.iconsprite.take().or_else(|| b.iconsprite.clone());
            if depth < 16 {
                todo.extend(raw[j].bases.iter().filter_map(|x| by_name.get(&x.to_ascii_lowercase()).map(|&k| (k, depth + 1))));
            }
        }
        out.push(c);
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.dedup_by(|a, b| a.name == b.name);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_counter_strike_definitions_read() {
        let c = parse(&shipped()).unwrap();
        assert!(c.len() > 50, "{}", c.len());
        let find = |n: &str| c.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("{n}"));
        let spawn = find("info_player_start");
        assert_eq!(spawn.kind, "point");
        assert!(spawn.keys.iter().any(|k| k.name == "angle"));
        assert_eq!(spawn.size, Some([-16.0, -16.0, -36.0, 16.0, 16.0, 36.0]));
        let light = find("light");
        let l = light.keys.iter().find(|k| k.name == "_light").unwrap();
        assert_eq!(l.kind, "color255");
        assert!(!l.help.is_empty());
        let door = find("func_door");
        assert_eq!(door.kind, "solid");
        let flags = door.keys.iter().find(|k| k.name == "spawnflags").unwrap();
        assert!(flags.flags.iter().any(|f| f.bit == 1));
        let rm = door.keys.iter().find(|k| k.name == "rendermode").unwrap();
        assert!(rm.choices.len() >= 5);
        assert!(door.keys.iter().any(|k| k.name == "targetname" && k.kind == "target_source"));
        let arm = find("armoury_entity");
        assert!(arm.keys.iter().find(|k| k.name == "item").unwrap().choices.len() >= 20);
        for cls in &c {
            assert!(!cls.description.is_empty(), "{} has no description", cls.name);
        }
        assert!(c.iter().all(|x| x.kind != "base"));
    }

    /// The stock entities checked against the game DLL we ship (EngineCoverage item 9): each
    /// is there with help, and the keys the game reads.
    #[test]
    fn stock_entities_from_the_game_dll() {
        let c = parse(&shipped()).unwrap();
        let find = |n: &str| c.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("{n} is missing"));
        let has = |n: &str, keys: &[&str]| {
            let cls = find(n);
            assert!(cls.description.len() > 20, "{n} needs help");
            for k in keys {
                assert!(cls.keys.iter().any(|x| x.name == *k), "{n} has no {k}");
            }
            cls
        };
        let point = [
            "trigger_random", "trigger_random_time", "trigger_random_unique", "trigger_setorigin", "env_global", "game_score", "game_counter",
            "game_counter_set", "game_team_master", "game_team_set", "game_player_team", "game_player_hurt", "path_track", "item_healthkit",
            "item_battery", "item_kevlar", "item_assaultsuit", "item_thighpack", "item_longjump", "ammo_9mm", "ammo_338magnum",
        ];
        let solid = [
            "game_zone_player", "momentary_door", "momentary_rot_button", "button_target", "func_tracktrain", "func_traincontrols",
            "func_vehiclecontrols", "func_trackchange", "func_trackautochange", "func_platrot", "func_guntarget", "func_tank",
            "func_tankmortar", "func_tanklaser", "func_tankcontrols", "func_healthcharger", "func_recharge",
        ];
        for n in point {
            assert_eq!(find(n).kind, "point", "{n}");
        }
        for n in solid {
            assert_eq!(find(n).kind, "solid", "{n}");
        }
        let r = has("trigger_random", &["targetname", "target_count", "target0", "target15", "min_delay", "max_delay"]);
        let f = &r.keys.iter().find(|k| k.name == "spawnflags").unwrap().flags;
        assert_eq!(f.iter().map(|x| x.bit).collect::<Vec<_>>(), vec![1, 2, 4, 8, 16]);
        has("trigger_setorigin", &["target", "copypointer", "offset", "angleoffset", "invert_x"]);
        has("env_global", &["globalstate", "triggermode", "initialstate"]);
        has("game_counter", &["frags", "health", "target", "master"]);
        has("game_zone_player", &["intarget", "outtarget", "incount", "outcount"]);
        has("game_team_master", &["teamindex", "triggerstate"]);
        has("path_track", &["target", "altpath", "message", "speed"]);
        has("func_tracktrain", &["target", "speed", "startspeed", "height", "wheels", "bank", "sounds", "volume"]);
        has("func_trackchange", &["train", "toptrack", "bottomtrack", "rotation", "movesnd"]);
        let t = has("func_tank", &["yawrate", "yawrange", "pitchrange", "barrel", "bullet", "bullet_damage", "persistence", "firespread", "angles"]);
        assert_eq!(t.keys.iter().find(|k| k.name == "firespread").unwrap().choices.len(), 5);
        has("func_tanklaser", &["laserentity"]);
        has("func_tankmortar", &["iMagnitude"]);
        has("momentary_rot_button", &["distance", "returnspeed", "target"]);
        has("func_healthcharger", &["health", "dmdelay"]);
        has("func_recharge", &["armorvalue", "dmdelay"]);
        has("item_healthkit", &["target", "spawnflags", "health"]);
        // the map-ending and team-moving ones say so first
        for n in ["game_end", "game_player_team"] {
            assert!(find(n).description.starts_with("Warning:"), "{n}");
        }
        // not in the DLL's working set: rpg_rocket isn't in Counter-Strike, so no func_tankrocket
        assert!(c.iter().all(|x| x.name != "func_tankrocket"));
    }

    #[test]
    fn standard_fgd_bits() {
        let text = r#"
            // a comment
            @BaseClass = Targetname [ targetname(target_source) : "Name" ]
            @BaseClass size(-8 -8 -8, 8 8 8) color(255 0 0) = Small []
            @PointClass base(Targetname, Small) studio("models/x.mdl") = thing : "A " + "thing"
            [
                health(integer) : "Health" : 10 : "How tough."
                mode(choices) : "Mode" : 1 =
                [
                    0 : "Off"
                    1 : "On"
                ]
                spawnflags(flags) =
                [
                    1 : "Starts on" : 1
                    4 : "Silent" : 0
                ]
                targetname(target_source) : "Its name (own)"
            ]
            @SolidClass = func_x : "X" []
            @mapsize(-4096, 4096)
        "#;
        let c = parse(text).unwrap();
        assert_eq!(c.len(), 2);
        let t = &c[1];
        assert_eq!(t.name, "thing");
        assert_eq!(t.description, "A thing");
        assert_eq!(t.size, Some([-8.0, -8.0, -8.0, 8.0, 8.0, 8.0]));
        assert_eq!(t.color, Some([255, 0, 0]));
        assert_eq!(t.keys[0].name, "targetname");
        assert_eq!(t.keys[0].label, "Its name (own)");
        let h = t.keys.iter().find(|k| k.name == "health").unwrap();
        assert_eq!((h.default.as_str(), h.help.as_str()), ("10", "How tough."));
        assert_eq!(t.keys.iter().find(|k| k.name == "mode").unwrap().choices.len(), 2);
        let f = &t.keys.iter().find(|k| k.name == "spawnflags").unwrap().flags;
        assert_eq!(f, &vec![Flag { bit: 1, label: "Starts on".into(), on: true }, Flag { bit: 4, label: "Silent".into(), on: false }]);
    }

    #[test]
    fn broken_files_say_where() {
        assert!(parse("@PointClass = x : \"never closed").unwrap_err().contains("Line 1"));
        assert!(parse("@PointClass = x [ a(string) ").is_err());
        assert!(parse("garbage").is_err());
        assert!(parse("@PointClass = x [ spawnflags(flags) = [ a : \"b\" ] ]").is_err());
        assert_eq!(parse("").unwrap().len(), 0);
    }

    /// 2.0 (editor parity): studio(), sprite() and iconsprite() are kept (inherited from bases),
    /// paths that could leave the game folder are dropped.
    #[test]
    fn display_helpers_are_read() {
        let c = parse(r#"
            @BaseClass studio("models/base.mdl") = HasModel []
            @PointClass base(HasModel) = inherits []
            @PointClass studio() = own_model []
            @PointClass sprite("sprites/glow01.spr") = glow_thing []
            @PointClass iconsprite("sprites/../x.spr") = bad_icon []
            @PointClass iconsprite("sprites\icon.spr") = icon_thing []
            @PointClass studio("models/x.spr") = wrong_kind []
        "#)
        .unwrap();
        let find = |n: &str| c.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("{n}"));
        assert_eq!(find("inherits").studio.as_deref(), Some("models/base.mdl"));
        assert_eq!(find("own_model").studio.as_deref(), Some(""));
        assert_eq!(find("glow_thing").sprite.as_deref(), Some("sprites/glow01.spr"));
        assert_eq!(find("bad_icon").iconsprite, None);
        assert_eq!(find("icon_thing").iconsprite.as_deref(), Some("sprites/icon.spr"));
        assert_eq!(find("wrong_kind").studio, None);
        let j = serde_json::to_value(find("glow_thing")).unwrap();
        assert_eq!(j["sprite"], "sprites/glow01.spr");
        assert!(j.get("studio").is_none());
    }

    /// 2.0 (editor parity): the compiler's entities ship, with the kinds and defaults the
    /// compiler needs (a missing hlvis/hlrad would cancel those stages).
    #[test]
    fn compiler_entities_ship() {
        let c = parse(&shipped()).unwrap();
        let find = |n: &str| c.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("{n}"));
        for n in ["func_detail", "info_hullshape"] {
            assert_eq!(find(n).kind, "solid", "{n}");
        }
        for n in ["info_texlights", "light_surface", "light_shadow", "light_bounce", "info_sunlight", "info_minlights", "info_smoothvalue", "info_translucent", "info_angularfade", "info_overview_point", "info_portal", "info_compile_parameters"] {
            assert_eq!(find(n).kind, "point", "{n}");
        }
        let cp = find("info_compile_parameters");
        let def = |k: &str| cp.keys.iter().find(|x| x.name == k).map(|x| x.default.clone()).unwrap();
        assert_eq!((def("hlcsg"), def("hlbsp"), def("hlvis"), def("hlrad")), ("1".into(), "1".into(), "2".into(), "1".into()));
        assert!(find("func_detail").keys.iter().any(|k| k.name == "zhlt_detaillevel"));
        // (one definition each: the compiler file doesn't fight cstrike.fgd)
        assert_eq!(parse(COMPILER_FGD).unwrap().len(), 14);
    }

    /// Every class in compiler.fgd is one the bundled compiler looks for by name (its programs
    /// hold the name). Needs the SDHLT tools: `LS_SDHLT_TOOLS=<...>/sdhlt/v1.3.1/tools cargo
    /// test compiler_fgd_matches_the_compiler -- --ignored`.
    #[test]
    #[ignore]
    fn compiler_fgd_matches_the_compiler() {
        let dir = std::path::PathBuf::from(std::env::var("LS_SDHLT_TOOLS").expect("LS_SDHLT_TOOLS"));
        let mut all = Vec::new();
        for p in ["sdHLCSG", "sdHLBSP", "sdHLVIS", "sdHLRAD"] {
            let f = ["Win64", "Win32"].iter().map(|d| dir.join(d).join(format!("{p}{}.exe", if *d == "Win64" { "_x64" } else { "" }))).find(|f| f.is_file()).or_else(|| Some(dir.join("Linux").join(p)).filter(|f| f.is_file())).expect(p);
            all.extend(std::fs::read(f).unwrap());
        }
        let has = |s: &str| all.windows(s.len()).any(|w| w == s.as_bytes());
        for c in parse(COMPILER_FGD).unwrap() {
            assert!(has(&c.name), "{} isn't in the compiler", c.name);
            for k in c.keys.iter().filter(|k| k.name.starts_with("zhlt_") || k.name.starts_with('_') || c.name == "info_compile_parameters") {
                assert!(has(&k.name), "{}.{} isn't in the compiler", c.name, k.name);
            }
        }
    }
}
