// The pseudo-locale: English with accents and about 40% more length, in brackets, to find
// text that isn't translatable yet (it stays plain), text cut off or overflowing when a
// language runs longer (German, Russian), and fonts missing accented letters. Placeholders
// ({{name}}) and markup (<b>...</b>) are kept as they are.
export const PSEUDO = "en-XA";
/** The right-to-left pseudo-locale: the page in RTL with English letters swapped for Arabic
 *  ones, to check RTL layout without a translation. Real right-to-left letters (not English
 *  between override marks) so the text mixes with numbers, map names and addresses the way an
 *  Arabic, Persian or Hebrew translation does, and the Arabic fonts get used. */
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

// a letter for each English one (by sound where there is one); the result is gibberish that
// joins and runs right to left like Arabic
const ARABIC: Record<string, string> = {
  a: "ا", b: "ب", c: "ك", d: "د", e: "ي", f: "ف", g: "غ", h: "ه", i: "ی", j: "ج", k: "ک", l: "ل", m: "م",
  n: "ن", o: "و", p: "پ", q: "ق", r: "ر", s: "س", t: "ت", u: "ؤ", v: "ڤ", w: "ۆ", x: "خ", y: "ي", z: "ز",
};

export function pseudoRtl(s: string): string {
  return s
    .split(/(\{\{[^}]*\}\}|<\/?\w+\s*\/?>|&\w+;)/)
    .map((part) => (/^(\{\{|<|&)/.test(part) ? part : [...part].map((ch) => ARABIC[ch.toLowerCase()] ?? ch).join("")))
    .join("");
}
