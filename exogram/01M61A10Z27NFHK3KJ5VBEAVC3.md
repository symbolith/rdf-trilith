---
aliases:
  - Project Rebase RDF Trilith on rdf-types
type:
  - "[Type Project](20251204171142)"
  - "[Type Factor](20260923150308)"
isPartOf:
  - "[Project Implement RDF Trilith](01M3N4VPA5QGM320ZH8QV72KCM)"
hasLead: "[Symbolith](20260816134144)"
hasIntent: "RDF Trilith is the lexical layer over rdf-types in place of rdf-syntax: its terms interpret into rdf-types resources, and its graphs and datasets implement the rdf-types traits."
hasInput:
  - "[Software rdf-types](01M61A10QZA7DMKQGPFMH9QGKT)"
  - "[Software rdf-syntax](01M61A10SJEHPWGSSTEG7DKD1Y)"
hasOutput:
  - "[Software RDF Trilith](20260830114137)"
vetting: unread
---

## Working On

<!-- dataview-serializer-js:
const pages = dv.pages();
const refers = (value, id) => String(value).replaceAll(".md)", ")").includes("(" + id + ")");
const statesOf = page => {
  const values = [page.hasState ?? []].flat().map(state => String(state).toLowerCase());
  return values.length ? values : ["intended"];
};
const stateOf = page => ["failed", "succeeded", "canceled", "suspended", "claimed", "stacked", "running", "recovering", "ready", "intended"]
  .find(state => statesOf(page).includes(state));
const line = act => "- [" + act.file.aliases[0] + "](" + act.file.name + ")";
const byAlias = (left, right) => left.file.aliases[0].localeCompare(right.file.aliases[0]);
const followed = act => pages
  .where(page => refers(act.follows, page.file.name)).array();
const membersOf = name => pages
  .where(page => refers(page.isPartOf, name)).array();
const members = [];
const queue = [dv.current().file.name];
while (queue.length) {
  for (const page of membersOf(queue.pop())) {
    if (!members.some(known => known.file.name === page.file.name)) {
      members.push(page);
      queue.push(page.file.name);
    }
  }
}
const candidates = [...new Map(
  [dv.current(), ...members].flatMap(act => followed(act)).concat(members)
    .map(page => [page.file.name, page])
).values()];
dv.paragraph(candidates
  .filter(act => ["claimed", "running", "recovering"].includes(stateOf(act)) && !membersOf(act.file.name).length)
  .sort(byAlias)
  .map(line)
  .join("\n"));
 -->

## Next Acts

<!-- dataview-serializer-js:
const pages = dv.pages();
const refers = (value, id) => String(value).replaceAll(".md)", ")").includes("(" + id + ")");
const statesOf = page => {
  const values = [page.hasState ?? []].flat().map(state => String(state).toLowerCase());
  return values.length ? values : ["intended"];
};
const stateOf = page => ["failed", "succeeded", "canceled", "suspended", "claimed", "stacked", "running", "recovering", "ready", "intended"]
  .find(state => statesOf(page).includes(state));
const line = act => "- [" + act.file.aliases[0] + "](" + act.file.name + ")";
const byAlias = (left, right) => left.file.aliases[0].localeCompare(right.file.aliases[0]);
const followed = act => pages
  .where(page => refers(act.follows, page.file.name)).array();
const membersOf = name => pages
  .where(page => refers(page.isPartOf, name)).array();
const members = [];
const queue = [dv.current().file.name];
while (queue.length) {
  for (const page of membersOf(queue.pop())) {
    if (!members.some(known => known.file.name === page.file.name)) {
      members.push(page);
      queue.push(page.file.name);
    }
  }
}
const candidates = [...new Map(
  [dv.current(), ...members].flatMap(act => followed(act)).concat(members)
    .map(page => [page.file.name, page])
).values()];
const isCandidate = act => candidates.some(page => page.file.name === act.file.name);
const preceded = act => followed(act)
  .some(page => isCandidate(page) && !["succeeded", "failed", "suspended", "canceled"].includes(stateOf(page)));
dv.paragraph(candidates
  .filter(act => ["intended", "ready"].includes(stateOf(act)) && !membersOf(act.file.name).length && !preceded(act))
  .sort(byAlias)
  .map(line)
  .join("\n"));
 -->
<!-- dataview-serializer-js-result -->
<!-- dataview-serializer-js-result-end -->

## Acts

<!-- dataview-serializer-js:
const pages = dv.pages();
const refers = (value, id) => String(value).replaceAll(".md)", ")").includes("(" + id + ")");
const line = act => "- [" + act.file.aliases[0] + "](" + act.file.name + ")";
const byAlias = (left, right) => left.file.aliases[0].localeCompare(right.file.aliases[0]);
const followed = act => pages
  .where(page => refers(act.follows, page.file.name)).array();
const membersOf = name => pages
  .where(page => refers(page.isPartOf, name)).array();
const members = [];
const queue = [dv.current().file.name];
while (queue.length) {
  for (const page of membersOf(queue.pop())) {
    if (!members.some(known => known.file.name === page.file.name)) {
      members.push(page);
      queue.push(page.file.name);
    }
  }
}
const isMember = act => members.some(page => page.file.name === act.file.name);
const heads = act => {
  const parts = membersOf(act.file.name);
  return parts.filter(page => !parts.some(part => refers(part.follows, page.file.name)));
};
const children = act => [...new Map(
  [...followed(act), ...heads(act)].map(page => [page.file.name, page])
).values()];
const tree = (acts, depth, path) => acts
  .filter(page => !path.includes(page.file.name))
  .sort(byAlias)
  .flatMap(page => [
    "    ".repeat(depth) + line(page),
    ...(isMember(page) ? tree(children(page), depth + 1, [...path, page.file.name]) : []),
  ]);
dv.paragraph(tree(children(dv.current()), 0, [dv.current().file.name]).join("\n"));
 -->
<!-- dataview-serializer-js-result -->
<!-- dataview-serializer-js-result-end -->
