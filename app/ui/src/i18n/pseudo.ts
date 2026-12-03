// The pseudo-locale: English with accents and about 40% more length, in brackets, to find
// text that isn't translatable yet (it stays plain), text cut off or overflowing when a
// language runs longer (German, Russian), and fonts missing accented letters. Placeholders
// ({{name}}) and markup (<b>...</b>) are kept as they are.
export const PSEUDO = "en-XA";
/** The right-to-left pseudo-locale: the page in RTL with English shown mirrored (each run
 *  of text between right-to-left override marks), to check RTL layout without a translation. */
export const PSEUDO_RTL = "en-XB";
export const isPseudo = (lang: string) => lang === PSEUDO || lang === PSEUDO_RTL;

const ACCENT: Record<string, string> = {
  a: "á", b: "ƀ", c: "ç", d: "đ", e: "é", f: "ƒ", g: "ĝ", h: "ĥ", i: "î", j: "ĵ", k: "ķ", l: "ļ", m: "ɱ",
  n: "ñ", o: "ö", p: "þ", q: "ǫ", r: "ŕ", s: "š", t: "ţ", u: "û", v: "ṽ", w: "ŵ", x: "ẋ", y: "ý", z: "ž",
  A: "Á", B: "Ɓ", C: "Ç", D: "Đ", E: "É", F: "Ƒ", G: "Ĝ", H: "Ĥ", I: "Î", J: "Ĵ", K: "Ķ", L: "Ļ", M: "Ṁ",
  N: "Ñ", O: "Ö", P: "Ƥ", Q: "Ǫ", R: "Ŕ", S: "Š", T: "Ţ", U: "Û", V: "Ṽ", W: "Ŵ", X: "Ẋ", Y: "Ý", Z: "Ž",
};
const PAD = " ·ŀöñĝéŕ·ţéẋţ·ƒöŕ·ţĥé·ļáýöûţ·ţéšţ";

export function pseudo(s: string): string {
  let out = "";
  let letters = 0;
  // keep {{name}}, <tag>, </tag>, <br/> and &entities; untouched
  for (const part of s.split(/(\{\{[^}]*\}\}|<\/?\w+\s*\/?>|&\w+;)/)) {
    if (/^(\{\{|<|&)/.test(part)) {
      out += part;
      continue;
    }
    for (const ch of part) {
      out += ACCENT[ch] ?? ch;
      if (/[A-Za-z]/.test(ch)) letters++;
    }
  }
  const pad = Math.max(1, Math.round(letters * 0.4));
  return `[${out}${PAD.repeat(Math.ceil(pad / PAD.length)).slice(0, pad)}]`;
}

export function pseudoRtl(s: string): string {
  return s
    .split(/(\{\{[^}]*\}\}|<\/?\w+\s*\/?>|&\w+;)/)
    .map((part) => (/^(\{\{|<|&)/.test(part) || !part.trim() ? part : `\u202e${part}\u202c`))
    .join("");
}
