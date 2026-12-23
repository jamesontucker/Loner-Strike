/** Release notes without HTML comments (`<!-- … -->`, notes to the people writing the changelog):
 * a line that held only a comment goes, a comment at the end of a line is cut off. No imports, so
 * tests read it straight. An unclosed `<!--` is left as written. */
export function withoutComments(text: string): string {
  const MARK = "\u0000";
  const cut = text.replace(/<!--[\s\S]*?-->/g, MARK);
  if (cut === text) return text;
  return cut
    .split(/\r?\n/)
    .filter((l) => !(l.includes(MARK) && l.split(MARK).join("").trim() === ""))
    .map((l) => (l.includes(MARK) ? l.split(MARK).join("").replace(/\s+$/, "") : l))
    .join("\n");
}
