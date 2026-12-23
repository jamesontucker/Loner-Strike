import { tr } from "../i18n";
import { useEffect, useState } from "react";
// the changelog, bundled with the app: what's new in this version, without asking the internet
import changelog from "../../../../CHANGELOG.md?raw";
import { withoutComments } from "./notesText";

/** A version's section of CHANGELOG.md ("## 1.0.0" up to the next "## "), or "". */
export function changelogFor(version: string): string {
  const lines = changelog.split(/\r?\n/);
  const at = lines.findIndex((l) => l.trim() === `## ${version}`);
  if (at < 0) return "";
  const out: string[] = [];
  for (const l of lines.slice(at + 1)) {
    if (l.startsWith("## ")) break;
    out.push(l);
  }
  return withoutComments(out.join("\n")).trim();
}

/** Release notes as the changelog writes them: "### " headings, "- " points, plain lines.
 * (A release's notes end with download help after a "---" line, which isn't shown here; HTML
 * comments, notes to the changelog's writers, never are.) */
export function ReleaseNotes({ text }: { text: string }) {
  const body = withoutComments(text).split(/\n---\s*\n/)[0].trim();
  const blocks: JSX.Element[] = [];
  let points: string[] = [];
  const flush = () => {
    if (points.length) blocks.push(<ul key={`u${blocks.length}`} className="plain-list notes-list">{points.map((p, i) => <li key={i}>{p}</li>)}</ul>);
    points = [];
  };
  for (const raw of body.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line) {
      flush();
      continue;
    }
    if (line.startsWith("- ")) points.push(line.slice(2));
    else if (line.startsWith("### ")) {
      flush();
      blocks.push(<h4 key={`h${blocks.length}`} className="notes-head">{line.slice(4)}</h4>);
    } else {
      flush();
      blocks.push(<p key={`p${blocks.length}`}>{line}</p>);
    }
  }
  flush();
  // the notes are written in English: laid out left to right (and in English's fonts) inside a
  // right-to-left page, or their punctuation lands on the wrong side
  return <div className="release-notes" lang="en" dir="ltr">{blocks}</div>;
}

const SEEN = "ls-seen-version";

/** Keys 0.1.2 and earlier saved (before SEEN existed), all only after something was used: with
 * any of them and no SEEN, this is an update from one of those versions, not a first install. */
const OLDER_KEYS = [
  "ls.section", "ls.setupLater", "ls.playDraft", "ls.scale", "ls.method", "ls.lan", "ls.homeHint", "ls.mapSort",
  "ls.modsSort", "ls.modsFilter", "ls.adminTab", "ls.communityTab", "ls.extrasTab", "ls.soundTab",
];

/** Whether an older version was used here, looked at as the page loads (before this version
 * saves any of the same keys). */
const USED_BEFORE = (() => {
  try {
    return OLDER_KEYS.some((k) => localStorage.getItem(k) !== null);
  } catch {
    return false;
  }
})();

/** The first time a new version opens: what changed, once, until dismissed. Not on a first
 * install (there's nothing it was new to). */
export function WhatsNew({ version }: { version?: string }) {
  const [show, setShow] = useState(false);
  useEffect(() => {
    if (!version) return;
    let seen: string | null = null;
    try {
      seen = localStorage.getItem(SEEN);
    } catch {
      return;
    }
    // (no SEEN: a first install, or an update from a version before it remembered one)
    if (seen === null && !USED_BEFORE) {
      try {
        localStorage.setItem(SEEN, version);
      } catch {
        /* storage off: nothing to remember it in */
      }
      return;
    }
    if (seen !== version && changelogFor(version)) setShow(true);
  }, [version]);
  if (!show || !version) return null;
  const dismiss = () => {
    try {
      localStorage.setItem(SEEN, version);
    } catch {
      /* storage off */
    }
    setShow(false);
  };
  return (
    <section className="panel whats-new" aria-label={tr("misc:whatsNew.title", { version })}>
      <div className="row between">
        <h3>{tr("misc:whatsNew.title", { version })}</h3>
        <button className="btn" onClick={dismiss}>{tr("misc:whatsNew.gotIt")}</button>
      </div>
      <ReleaseNotes text={changelogFor(version)} />
    </section>
  );
}
