import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import MiniSearch from 'minisearch';
import { parse as parseYaml } from 'yaml';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '../..');
const contentRoot = path.join(repoRoot, 'reference-content');

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(contentRoot, rel), 'utf8'));
}

function loadAllContent() {
  const categories = readJson('categories.json');
  const projectIndex = readJson('projects/generated-index.json');
  const projectGuides = readJson('projects/project-guides.json');

  const topics = fs
    .readdirSync(path.join(contentRoot, 'topics'))
    .filter((f) => f.endsWith('.md'))
    .map((f) => {
      const raw = fs.readFileSync(path.join(contentRoot, 'topics', f), 'utf8');
      const m = /^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/.exec(raw);
      assert.ok(m, `Invalid frontmatter in ${f}`);
      const fm = parseYaml(m[1]);
      return { ...fm, body: m[2] };
    });

  const syntax = fs
    .readdirSync(path.join(contentRoot, 'syntax'))
    .filter((f) => f.endsWith('.json'))
    .flatMap((f) => readJson(`syntax/${f}`));

  const comparisons = fs
    .readdirSync(path.join(contentRoot, 'comparisons'))
    .filter((f) => f.endsWith('.json'))
    .flatMap((f) => readJson(`comparisons/${f}`));

  const errors = readJson('errors/errors.json');
  const snippets = readJson('snippets/snippets.json');

  return { categories, topics, syntax, comparisons, errors, snippets, projects: projectIndex.projects, projectGuides };
}

function testSearchIndex(data) {
  const docs = [
    ...data.topics.map((t) => ({
      key: `topic:${t.id}`,
      type: 'topic',
      title: t.title,
      subtitle: t.shortDescription,
      category: t.category,
      difficulty: t.difficulty,
      projects: t.projects,
      aliases: t.aliases.join(' '),
      tags: t.tags.join(' '),
      code: t.body,
      body: t.body,
    })),
    ...data.syntax.map((s) => ({
      key: `syntax:${s.id}`,
      type: 'syntax',
      title: s.title,
      subtitle: s.explanation,
      category: s.category,
      difficulty: '',
      projects: s.sourceProject ? [s.sourceProject] : [],
      aliases: s.group,
      tags: s.tags.join(' '),
      code: `${s.minimalTemplate}\n${s.example}`,
      body: s.explanation,
    })),
    ...data.comparisons.map((c) => ({
      key: `comparison:${c.id}`,
      type: 'comparison',
      title: c.title,
      subtitle: c.summary,
      category: c.category,
      difficulty: '',
      projects: [],
      aliases: `${c.leftLabel} ${c.rightLabel}`,
      tags: c.tags.join(' '),
      code: c.syntaxExamples,
      body: c.definition,
    })),
    ...data.errors.map((e) => ({
      key: `error:${e.id}`,
      type: 'error',
      title: e.code ? `${e.code}: ${e.title}` : e.title,
      subtitle: e.meaning,
      category: e.category,
      difficulty: '',
      projects: [],
      aliases: e.code ?? '',
      tags: e.tags.join(' '),
      code: `${e.incorrectCode}\n${e.correctedCode}`,
      body: e.whyItHappens,
    })),
    ...data.snippets.map((sn) => ({
      key: `snippet:${sn.id}`,
      type: 'snippet',
      title: sn.title,
      subtitle: sn.description,
      category: sn.category,
      difficulty: '',
      projects: sn.sourceProject ? [sn.sourceProject] : [],
      aliases: '',
      tags: sn.tags.join(' '),
      code: sn.code,
      body: sn.explanation,
    })),
    ...data.projects.map((p) => ({
      key: `project:${p.id}`,
      type: 'project',
      title: `Lesson ${p.lessonNumber}: ${p.title}`,
      subtitle: p.readmeSummary,
      category: 'rust-backend-development',
      difficulty: '',
      projects: [p.id],
      aliases: p.packageName,
      tags: p.dependencies.map((d) => d.name).join(' '),
      code: '',
      body: p.readmeSummary,
    })),
  ];

  const mini = new MiniSearch({
    idField: 'key',
    fields: ['title', 'aliases', 'tags', 'subtitle', 'code', 'body'],
    storeFields: ['key', 'type', 'category', 'difficulty', 'projects'],
    searchOptions: {
      boost: { title: 5, aliases: 4, tags: 3, subtitle: 2, code: 1.8, body: 1 },
      prefix: true,
      fuzzy: 0.2,
    },
  });
  mini.addAll(docs);

  const requiredQueries = [
    'String vs &str',
    'Vec<T>',
    'HashMap<K, V>',
    'Option',
    'Result',
    'unwrap vs expect',
    'derive(Debug)',
    'From and Into',
    'Trait bounds',
    'where clauses',
    'dyn Trait',
    'Box<dyn Trait>',
    'Lifetime annotations',
    "'static",
    'Deref coercion',
    'Rc vs Arc',
    'Mutex vs RwLock',
    'async move',
    'tokio::spawn',
    'Serde rename',
    'Axum extractors',
    'SQLx transactions',
    'JWT validation',
  ];

  for (const q of requiredQueries) {
    const hits = mini.search(q);
    assert.ok(hits.length > 0, `Expected search results for query "${q}"`);
  }

  // Test category filter
  const traitsHits = mini.search('traits').filter((r) => r.category === 'traits-and-generics');
  assert.ok(traitsHits.length > 0, 'Expected filtered results in traits-and-generics');

  // Test project filter
  const lesson19Hits = mini.search('transaction').filter((r) => r.projects.includes('19_axum_postgres_and_crud'));
  assert.ok(lesson19Hits.length > 0, 'Expected project-filtered results for 19_axum_postgres_and_crud');

  // Test dynamic topic addition into search index
  mini.add({
    key: 'topic:custom-pin-test',
    type: 'topic',
    title: 'Pin and Unpin Deep Dive',
    subtitle: 'Self-referential futures',
    category: 'async-and-concurrency',
    difficulty: 'advanced',
    projects: [],
    aliases: 'pinning',
    tags: 'pin unpin',
    code: 'std::pin::Pin::new(&mut x)',
    body: 'Self-referential structs',
  });
  const customHit = mini.search('Unpin');
  assert.ok(customHit.some((h) => h.id === 'topic:custom-pin-test'), 'Expected newly added custom topic in search');

  console.log(`Search & filter tests PASSED (${requiredQueries.length} required queries + filters + dynamic topic addition).`);
}

function testRustSnippetsCompile(data) {
  const stdOnlySnippetIds = [
    'snippet-struct-template',
    'snippet-enum-template',
    'snippet-trait-impl',
    'snippet-generic-function',
    'snippet-builder-pattern',
    'snippet-tokio-task', // uses tokio; skip here
    'snippet-channel',
    'snippet-arc-mutex',
  ].filter((id) => id !== 'snippet-tokio-task');

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'rustvault-check-'));
  try {
    for (const id of stdOnlySnippetIds) {
      const sn = data.snippets.find((s) => s.id === id);
      assert.ok(sn, `Missing snippet ${id}`);
      const rsFile = path.join(tmpDir, `${id}.rs`);
      const outFile = path.join(tmpDir, `${id}.rmeta`);
      fs.writeFileSync(rsFile, sn.code, 'utf8');
      execFileSync('rustc', ['--edition', '2024', '--crate-type', 'lib', '--emit=metadata', '-o', outFile, rsFile], {
        stdio: 'pipe',
      });
    }
    console.log(`rustc --edition 2024 compilation check PASSED for ${stdOnlySnippetIds.length} std-only snippets.`);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function main() {
  const data = loadAllContent();
  assert.ok(data.projects.length >= 37, `Expected at least 37 workspace projects, got ${data.projects.length}`);
  assert.ok(data.topics.length >= 33, `Expected at least 33 structured topics, got ${data.topics.length}`);
  assert.ok(data.comparisons.length >= 22, 'Expected at least 22 comparisons');
  assert.ok(data.errors.length >= 14, 'Expected at least 14 error recipes');
  assert.ok(data.snippets.length >= 21, 'Expected at least 21 snippets');

  testSearchIndex(data);
  testRustSnippetsCompile(data);
  console.log('All RustVault automated checks PASSED.');
}

main();
