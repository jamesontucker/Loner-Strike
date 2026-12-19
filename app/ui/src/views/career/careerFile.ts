// The career file with everything (career/bundle.rs, K-27): a zip, career.json first and stored,
// then its recordings, scrapbook pictures and clan site files. What the page needs of it: sizes in
// words, a big file from the app in parts (a phone's download), and reading a picked file back.
import { fmtFixed } from "../../i18n";

/** the app sends a big file in parts this size (bundle.rs PART) */
export const PART = 16 << 20;

/** bytes in words: "840 KB", "12 MB", "1.4 GB" */
export function sizeText(b: number | undefined): string {
  if (!b || !Number.isFinite(b)) return "0 MB";
  if (b < 1 << 20) return `${Math.max(1, Math.round(b / 1024))} KB`;
  if (b < 1 << 30) return `${Math.round(b / (1 << 20))} MB`;
  return `${fmtFixed(b / (1 << 30), 1)} GB`;
}

/** What /export/size answers: the file's size before it's made, by part, in bytes */
export type ExportSize = { ok: true; total: number; career: number; recordings: number; pictures: number; site: number; files: { recordings: number; pictures: number; site: number }; max: number; fits: boolean };

/** A big file from the app in its parts (`base`/0, /1, ...), as one Blob. The first part's
 *  X-Total-Size says how big it is; without it, a part shorter than PART is the last. */
export async function fetchParts(base: string): Promise<Blob> {
  const parts: Blob[] = [];
  let got = 0;
  for (let n = 0; n < 1 << 16; n++) {
    const r = await fetch(`${base}/${n}`, { credentials: "same-origin", headers: { "X-Panel": "1" } });
    if (!r.ok) {
      if (n > 0 && r.status === 404) break;
      throw new Error(`HTTP ${r.status}`);
    }
    const b = await r.blob();
    parts.push(b);
    got += b.size;
    const total = Number(r.headers.get("X-Total-Size"));
    if (total > 0 ? got >= total : b.size < PART) break;
  }
  return new Blob(parts, { type: "application/zip" });
}

/** Hands a Blob to the browser as a download */
export function saveBlob(name: string, blob: Blob) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

/** A picked career file's career part (its career.json, or the whole of a file from before), or
 *  "cut" when it isn't whole: a download that didn't finish. Reads only the file's start and end. */
export async function careerPart(f: Blob): Promise<Record<string, unknown> | null | "cut"> {
  const head = new Uint8Array(await f.slice(0, 4).arrayBuffer());
  const zip = head[0] === 0x50 && head[1] === 0x4b && head[2] === 3 && head[3] === 4;
  if (!zip) {
    try {
      return JSON.parse(await f.text()) as Record<string, unknown>;
    } catch {
      return "cut";
    }
  }
  // whole: the zip's end record at the very end, its directory ending right where that record starts
  const tailLen = Math.min(f.size, 22 + 0xffff);
  const tail = new DataView(await f.slice(f.size - tailLen).arrayBuffer());
  let end = -1;
  for (let i = tailLen - 22; i >= 0; i--) {
    if (tail.getUint32(i, true) === 0x06054b50 && i + 22 + tail.getUint16(i + 20, true) === tailLen) {
      end = i;
      break;
    }
  }
  if (end < 0) return "cut";
  const dirSize = tail.getUint32(end + 12, true);
  const dirAt = tail.getUint32(end + 16, true);
  // (past 4 GB the sizes are in the zip64 record before it: the end record at the end is enough)
  if (dirAt !== 0xffffffff && dirAt + dirSize !== f.size - tailLen + end) return "cut";
  const lh = new DataView(await f.slice(0, 30).arrayBuffer());
  const method = lh.getUint16(8, true);
  const size = lh.getUint32(18, true);
  const nameLen = lh.getUint16(26, true);
  const extraLen = lh.getUint16(28, true);
  const name = await f.slice(30, 30 + nameLen).text();
  if (name !== "career.json" || method !== 0) return null;
  const from = 30 + nameLen + extraLen;
  try {
    return JSON.parse(await f.slice(from, from + size).text()) as Record<string, unknown>;
  } catch {
    return "cut";
  }
}
