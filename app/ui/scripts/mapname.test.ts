// P5 (QA4-A): map names the Compile panel refuses before a compile (src/views/tools/editor/mapName.ts).
//   node scripts/test-mapname.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { mapNameProblem, mapNameProblemText } from "../src/views/tools/editor/mapName";

const key = (n: string) => mapNameProblem(n)?.key ?? "";

test("Windows device names, names of only _ and -, and the usual rules", () => {
  for (const n of ["con", "CON", "nul", "Aux", "prn", "com1", "COM9", "lpt3"]) assert.equal(key(n), "editor:mapNameCheck.windowsDevice", n);
  for (const n of ["_", "-", "__-"]) assert.equal(key(n), "editor:mapNameCheck.needsLetter", n);
  for (const n of ["a b", "../x", "x".repeat(32)]) assert.equal(key(n), "editor:mapNameCheck.characters", n);
  for (const n of ["", "con_rats", "com10", "aux_1", "nul2x", "de_dust2", "a"]) assert.equal(mapNameProblem(n), null, n);
});

test("said in English by default", () => {
  assert.match(mapNameProblemText(mapNameProblem("con")), /Windows keeps that name/);
  assert.equal(mapNameProblemText(mapNameProblem("a b")), "Map names can only use letters, numbers, _ and - (up to 31).");
  assert.equal(mapNameProblemText(null), "");
});
