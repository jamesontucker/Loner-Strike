#!/usr/bin/env python3
"""Every lonerstrike.com docs/reference link the app, plugins and the site itself use, checked
against the ids docs.html and the reference pages really have.

  python3 scripts/site-docs-links.py            # a table of app links, then problems; exit 1 on any
  python3 scripts/site-docs-links.py --md FILE  # also write the table as Markdown

The docs page shows the topic that holds any element id (its script walks up to .topic), so a
link stays good as long as the id exists somewhere in docs.html, even after the topic moved.
Old ids that no longer have a heading of their own are kept as <span id> aliases there.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"


def ids_in(path: Path) -> set:
    return set(re.findall(r'\bid="([^"]+)"', path.read_text(encoding="utf-8")))


def git_grep(pattern: str, paths: list) -> list:
    out = subprocess.run(["git", "grep", "-n", "-I", "-E", pattern, "--", *paths], cwd=ROOT,
                         capture_output=True, text=True).stdout
    return [l for l in out.splitlines() if l]


APP_PATHS = ["app/ui/src", "app/src-tauri/src", "plugins", "catalog", "mods",
             ":!*.spec.ts", ":!app/ui/tests", ":!app/ui/e2e"]
# (other languages' locale files carry the same links as English; checked once, from en)
APP_PATHS += [f":!app/ui/src/locales/{d.name}" for d in (ROOT / "app/ui/src/locales").iterdir()
              if d.is_dir() and d.name != "en"]


def app_links():
    """(anchor or page, where) for every docs/reference link in the app."""
    found = []
    pats = [
        (r'lonerstrike\.com/docs#([A-Za-z0-9_-]+)', "docs"),
        (r'DOCS_URL\}#([A-Za-z0-9_-]+)', "docs"),
        (r'\bdocs=\{?"([a-z0-9-]+)"', "docs"),
        (r'<DocsLink to="([a-z0-9-]+)"', "docs"),
        (r'lonerstrike\.com/(reference/[A-Za-z0-9_./-]*)', "ref"),
    ]
    for pat, kind in pats:
        for line in git_grep(pat, APP_PATHS):
            where, _, text = line.partition(":")
            lineno, _, text = text.partition(":")
            for m in re.finditer(pat, text):
                found.append((kind, m.group(1), f"{where}:{lineno}"))
    # TOOL_DOCS (tool id -> docs id), Settings' TROUBLE rows and the reference pages map
    src = (ROOT / "app/ui/src/views/DocsLink.tsx").read_text()
    block = src.split("export const TOOL_DOCS", 1)[1].split("};", 1)[0]
    for m in re.finditer(r'^\s+(\w+): "([a-z0-9-]+)",', block, re.M):
        found.append(("docs", m.group(2), f"app/ui/src/views/DocsLink.tsx TOOL_DOCS.{m.group(1)}"))
    for m in re.finditer(r'page: "([a-z0-9.-]+)"', src):
        found.append(("ref", "reference/" + m.group(1), "app/ui/src/views/DocsLink.tsx TOOL_REFERENCE"))
    trouble = (ROOT / "app/ui/src/views/AppSettings.tsx").read_text()
    t = trouble.split("const TROUBLE", 1)[1].split("];", 1)[0]
    for m in re.finditer(r'"([a-z0-9-]+)"\],', t):
        found.append(("docs", m.group(1), "app/ui/src/views/AppSettings.tsx TROUBLE"))
    # (ids made by the page itself from a heading, like docs#bad-rcon, count as long as docs.html has them)
    return found


def site_links():
    """(page, anchor, where) for every internal docs link on the site's own pages."""
    out = []
    for page in ["index.html", "docs.html", "welcome.html", "thanks.html", "404.html", "privacy.html", "terms.html"]:
        p = SITE / page
        if not p.exists():
            continue
        for n, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            for m in re.finditer(r'href="(docs(?:\.html)?)?#([A-Za-z0-9_-]+)"', line):
                target = "docs.html" if (m.group(1) or page == "docs.html") else page
                if not m.group(1) and page != "docs.html":
                    continue  # the page's own anchors
                out.append((target, m.group(2), f"site/{page}:{n}"))
    for txt in ["llms.txt", "llms-full.txt"]:
        p = SITE / txt
        for n, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            for m in re.finditer(r'lonerstrike\.com/docs#([A-Za-z0-9_-]+)', line):
                out.append(("docs.html", m.group(1), f"site/{txt}:{n}"))
    return out


def main():
    docs_ids = ids_in(SITE / "docs.html")
    # ids the page's script gives h3 headings (under their h2): "<h2 id>-<slug>" - not checked here,
    # only real ids count, so a link to one of those must be written into the page.
    problems = []
    rows = []
    for kind, target, where in sorted(set(app_links())):
        if kind == "docs":
            ok = target in docs_ids
            rows.append((f"docs#{target}", where, "ok" if ok else "MISSING"))
            if not ok:
                problems.append(f"app link docs#{target} ({where}) has no id in docs.html")
        else:
            page = target[len("reference/"):] or "index.html"
            ok = (SITE / "reference" / page).exists()
            rows.append((target, where, "ok" if ok else "MISSING"))
            if not ok:
                problems.append(f"app link {target} ({where}) has no page")
    for page, anchor, where in site_links():
        if page == "docs.html" and anchor not in docs_ids:
            problems.append(f"site link docs#{anchor} ({where}) has no id in docs.html")
    for r in rows:
        print(" | ".join(r))
    print()
    for p in problems:
        print("PROBLEM:", p)
    print(f"{len(rows)} app links, {len(problems)} problems")
    if "--md" in sys.argv:
        dest = Path(sys.argv[sys.argv.index("--md") + 1]).expanduser()
        dest.write_text("\n".join(f"| `{a}` | {b} | {c} |" for a, b, c in rows) + "\n", encoding="utf-8")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
