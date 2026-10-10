// EPIC-18: transcribe the design tool's range weights into ranges.json, once.
// btnW and bbW are copied verbatim from
// docs/spikes/component_library/Poker Component Library.dc.html:342-383.
// Run: node docs/spikes/figures/transcribe-ranges.mjs > books/hello-playbook/figures/ranges.json
const R = 'AKQJT98765432';
const btnW = (i, j) => {
  if (i === j) return 1;
  if (i < j) { const hi = i, lo = j;
    if (hi === 0 || lo - hi === 1) return 1;
    if (hi === 1) return 1;
    if (hi === 2) return lo <= 10 ? 1 : 0.5;
    if (hi === 3) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 4) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 5) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 6) return lo <= 9 ? 1 : 0;
    if (hi === 7) return lo <= 10 ? 1 : 0;
    if (hi === 8) return lo <= 10 ? 1 : 0;
    if (hi === 9) return lo === 10 ? 1 : (lo === 11 ? 0.5 : 0);
    if (hi === 10) return lo === 11 ? 0.5 : 0;
    return 0; }
  const hi = j, lo = i;
  if (hi === 0) return lo <= 10 ? 1 : 0.5;
  if (hi === 1) return lo <= 6 ? 1 : (lo === 7 ? 0.5 : 0);
  if (hi === 2) return lo <= 5 ? 1 : (lo === 6 ? 0.5 : 0);
  if (hi === 3) return lo <= 5 ? 1 : 0;
  if (hi === 4) return lo === 5 ? 1 : 0;
  if (hi === 5) return lo === 6 ? 0.5 : 0;
  return 0;
};
const bbW = (i, j) => {
  if (i === j) return i >= 3 ? 1 : 0.5;
  if (i < j) { const hi = i, lo = j;
    if (hi === 0) return lo >= 5 ? 1 : 0.5;
    if (lo - hi <= 3 || hi <= 2) return 1;
    if (hi <= 6) return 1;
    return lo <= 11 ? 0.5 : 0; }
  const hi = j, lo = i;
  if (hi === 0) return lo <= 6 ? 1 : 0.5;
  if (hi === 1) return lo <= 6 ? 1 : (lo <= 8 ? 0.5 : 0);
  if (hi === 2) return lo <= 6 ? 1 : 0;
  if (hi === 3) return lo <= 5 ? 1 : 0;
  if (hi === 4) return lo === 5 ? 1 : 0;
  if (lo - hi === 1 && hi <= 7) return 0.5;
  return 0;
};
const handName = (i, j) => i === j ? R[i] + R[j] : (i < j ? R[i] + R[j] + 's' : R[j] + R[i] + 'o');
const combosOf = (i, j) => i === j ? 6 : (i < j ? 4 : 12);

const lines = [];
for (let i = 0; i < 13; i++) for (let j = 0; j < 13; j++) {
  lines.push(`    { "hand": "${handName(i, j)}", "combos": ${combosOf(i, j)}, "weights": { "btn": ${btnW(i, j)}, "bb": ${bbW(i, j)} } }`);
}
process.stdout.write(`{
  "ranks": "${R}",
  "views": [{ "id": "btn", "label": "BTN open" }, { "id": "bb", "label": "BB defend" }],
  "cells": [
${lines.join(',\n')}
  ]
}
`);
