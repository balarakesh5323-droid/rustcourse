import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse as parseYaml } from 'yaml';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const repoRoot = path.resolve(__dirname, '../..');
const contentRoot = path.join(repoRoot, 'reference-content');

const errors = [];
const warnings = [];

function fail(msg) {
  errors.push(msg);
}

function warn(msg) {
  warnings.push(msg);
}

function readJson(relPath) {
  const full = path.join(contentRoot, relPath);
  if (!fs.existsSync(full)) {
    fail(`Missing required file: ${relPath}`);
    return null;
  }
  try {
    return JSON.parse(fs.readFileSync(full, 'utf8'));
  } catch (err) {
    fail(`Invalid JSON in ${relPath}: ${err.message}`);
    return null;
  }
}

function parseFrontmatter(raw, relPath) {
  const match = /^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/.exec(raw);
  if (!match) {
    fail(`Topic ${relPath} is missing YAML frontmatter (--- ... ---)`);
    return null;
  }
  try {
    const data = parseYaml(match[1]);
    return { data, body: match[2] };
  } catch (err) {
    fail(`Invalid YAML frontmatter in ${relPath}: ${err.message}`);
    return null;
  }
}

function checkBalancedDelimiters(code, label) {
  // Check basic brace/paren/bracket balance outside strings & comments so illustrative snippets stay syntactically sane
  let braces = 0;
  let parens = 0;
  let brackets = 0;
  let inLineComment = false;
  let inBlockComment = 0;
  let inString = false;
  let escape = false;

  for (let i = 0; i < code.length; i += 1) {
    const ch = code[i];
    const next = code[i + 1];

    if (inLineComment) {
      if (ch === '\n') inLineComment = false;
      continue;
    }
    if (inBlockComment > 0) {
      if (ch === '/' && next === '*') {
        inBlockComment += 1;
        i += 1;
      } else if (ch === '*' && next === '/') {
        inBlockComment -= 1;
        i += 1;
      }
      continue;
    }
    if (inString) {
      if (escape) {
        escape = false;
      } else if (ch === '\\') {
        escape = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }
    if (ch === '/' && next === '/') {
      inLineComment = true;
      i += 1;
      continue;
    }
    if (ch === '/' && next === '*') {
      inBlockComment += 1;
      i += 1;
      continue;
    }
    if (ch === '"') {
      inString = true;
      continue;
    }
    if (ch === '{') braces += 1;
    else if (ch === '}') braces -= 1;
    else if (ch === '(') parens += 1;
    else if (ch === ')') parens -= 1;
    else if (ch === '[') brackets += 1;
    else if (ch === ']') brackets -= 1;

    if (braces < 0 || parens < 0 || brackets < 0) {
      fail(`Unbalanced closing delimiter in Rust code (${label})`);
      return;
    }
  }
  if (braces !== 0 || parens !== 0 || brackets !== 0) {
    // Allow intentional ellipsis placeholders like `{ ... }` only if balanced; here braces/parens/brackets must balance!
    fail(`Unclosed delimiter in Rust code (${label}): braces=${braces}, parens=${parens}, brackets=${brackets}`);
  }
}

function main() {
  const categories = readJson('categories.json') ?? [];
  const categoryIds = new Set(categories.map((c) => c.id));

  const projectIndex = readJson('projects/generated-index.json');
  const projectIds = new Set((projectIndex?.projects ?? []).map((p) => p.id));
  const projectGuides = readJson('projects/project-guides.json') ?? {};

  // Check every indexed project has a guide
  for (const pid of projectIds) {
    if (!projectGuides[pid]) {
      fail(`Project ${pid} is missing an entry in projects/project-guides.json`);
    }
  }

  // Validate topics
  const topicsDir = path.join(contentRoot, 'topics');
  const topicFiles = fs.readdirSync(topicsDir).filter((f) => f.endsWith('.md')).sort();
  const topicIds = new Set();
  const parsedTopics = [];

  for (const file of topicFiles) {
    const relPath = `topics/${file}`;
    const raw = fs.readFileSync(path.join(topicsDir, file), 'utf8');
    const parsed = parseFrontmatter(raw, relPath);
    if (!parsed) continue;
    const { data, body } = parsed;
    const stem = path.basename(file, '.md');
    if (data.id !== stem) fail(`${relPath}: frontmatter id "${data.id}" must match filename "${stem}"`);
    if (topicIds.has(data.id)) fail(`Duplicate topic id: ${data.id}`);
    topicIds.add(data.id);

    for (const req of ['id', 'title', 'shortDescription', 'category', 'difficulty', 'tags', 'aliases', 'prerequisites', 'related', 'projects', 'lastUpdated', 'officialDocs']) {
      if (data[req] === undefined) fail(`${relPath}: missing frontmatter field "${req}"`);
    }
    if (!categoryIds.has(data.category)) fail(`${relPath}: unknown category "${data.category}"`);
    if (!['beginner', 'intermediate', 'advanced'].includes(data.difficulty)) {
      fail(`${relPath}: invalid difficulty "${data.difficulty}"`);
    }
    for (const pid of data.projects ?? []) {
      if (!projectIds.has(pid)) fail(`${relPath}: unknown project "${pid}"`);
    }
    for (const doc of data.officialDocs ?? []) {
      if (!doc.title || !doc.url?.startsWith('https://')) {
        fail(`${relPath}: invalid officialDocs entry`);
      }
    }

    // Check internal topic links and rust code blocks
    const rustFenceRe = /```rust\r?\n([\s\S]*?)\r?\n```/g;
    let m;
    let idx = 0;
    while ((m = rustFenceRe.exec(body)) !== null) {
      idx += 1;
      checkBalancedDelimiters(m[1], `${relPath} block #${idx}`);
    }

    parsedTopics.push({ relPath, data, body });
  }

  // Validate cross-links in topics
  for (const { relPath, data, body } of parsedTopics) {
    for (const pre of data.prerequisites ?? []) {
      if (!topicIds.has(pre)) fail(`${relPath}: broken prerequisite topic "${pre}"`);
    }
    for (const rel of data.related ?? []) {
      if (!topicIds.has(rel)) fail(`${relPath}: broken related topic "${rel}"`);
    }
    const linkRe = /\]\(\/topics\/([a-z0-9-]+)\)/g;
    let lm;
    while ((lm = linkRe.exec(body)) !== null) {
      if (!topicIds.has(lm[1])) fail(`${relPath}: broken markdown link /topics/${lm[1]}`);
    }
  }

  // Validate project guide topic references
  for (const [pid, guide] of Object.entries(projectGuides)) {
    for (const c of guide.concepts ?? []) {
      if (!topicIds.has(c.topicId)) fail(`project-guides[${pid}]: unknown topicId "${c.topicId}"`);
    }
    for (const [fpath, fg] of Object.entries(guide.fileGuides ?? {})) {
      for (const tid of fg.concepts ?? []) {
        if (!topicIds.has(tid)) fail(`project-guides[${pid}].fileGuides[${fpath}]: unknown topicId "${tid}"`);
      }
      for (const ex of fg.excerpts ?? []) {
        checkBalancedDelimiters(ex.code, `project-guides[${pid}].${fpath} (${ex.label})`);
      }
    }
  }

  // Validate syntax files
  const syntaxDir = path.join(contentRoot, 'syntax');
  const syntaxIds = new Set();
  let syntaxCount = 0;
  for (const file of fs.readdirSync(syntaxDir).filter((f) => f.endsWith('.json'))) {
    const entries = readJson(`syntax/${file}`) ?? [];
    for (const entry of entries) {
      syntaxCount += 1;
      if (syntaxIds.has(entry.id)) fail(`Duplicate syntax id: ${entry.id}`);
      syntaxIds.add(entry.id);
      if (!categoryIds.has(entry.category)) fail(`syntax/${file}[${entry.id}]: unknown category "${entry.category}"`);
      if (!topicIds.has(entry.topicId)) fail(`syntax/${file}[${entry.id}]: unknown topicId "${entry.topicId}"`);
      if (entry.sourceProject && !projectIds.has(entry.sourceProject)) {
        fail(`syntax/${file}[${entry.id}]: unknown sourceProject "${entry.sourceProject}"`);
      }
      checkBalancedDelimiters(entry.example, `syntax/${file}[${entry.id}].example`);
    }
  }

  // Validate comparisons
  const compDir = path.join(contentRoot, 'comparisons');
  const compIds = new Set();
  let compCount = 0;
  for (const file of fs.readdirSync(compDir).filter((f) => f.endsWith('.json'))) {
    const entries = readJson(`comparisons/${file}`) ?? [];
    for (const entry of entries) {
      compCount += 1;
      if (compIds.has(entry.id)) fail(`Duplicate comparison id: ${entry.id}`);
      compIds.add(entry.id);
      if (!categoryIds.has(entry.category)) fail(`comparisons/${file}[${entry.id}]: unknown category`);
      for (const tid of entry.relatedTopics ?? []) {
        if (!topicIds.has(tid)) fail(`comparisons/${file}[${entry.id}]: unknown relatedTopic "${tid}"`);
      }
      checkBalancedDelimiters(entry.syntaxExamples, `comparisons/${file}[${entry.id}].syntaxExamples`);
    }
  }

  // Validate errors
  const errEntries = readJson('errors/errors.json') ?? [];
  const errIds = new Set();
  for (const entry of errEntries) {
    if (errIds.has(entry.id)) fail(`Duplicate error id: ${entry.id}`);
    errIds.add(entry.id);
    if (!categoryIds.has(entry.category)) fail(`errors[${entry.id}]: unknown category`);
    for (const tid of entry.relatedTopics ?? []) {
      if (!topicIds.has(tid)) fail(`errors[${entry.id}]: unknown relatedTopic "${tid}"`);
    }
    checkBalancedDelimiters(entry.correctedCode, `errors[${entry.id}].correctedCode`);
  }

  // Validate snippets
  const snippetEntries = readJson('snippets/snippets.json') ?? [];
  const snippetIds = new Set();
  for (const entry of snippetEntries) {
    if (snippetIds.has(entry.id)) fail(`Duplicate snippet id: ${entry.id}`);
    snippetIds.add(entry.id);
    if (!categoryIds.has(entry.category)) fail(`snippets[${entry.id}]: unknown category`);
    for (const tid of entry.relatedTopics ?? []) {
      if (!topicIds.has(tid)) fail(`snippets[${entry.id}]: unknown relatedTopic "${tid}"`);
    }
    if (entry.sourceProject && !projectIds.has(entry.sourceProject)) {
      fail(`snippets[${entry.id}]: unknown sourceProject "${entry.sourceProject}"`);
    }
    if (entry.language === 'rust') {
      checkBalancedDelimiters(entry.code, `snippets[${entry.id}].code`);
    }
  }

  // Validate patterns & glossary
  const patterns = readJson('patterns/patterns.json');
  if (patterns) {
    for (const sc of patterns.quickShortcuts ?? []) {
      if (sc.targetType === 'topic' && !topicIds.has(sc.targetId)) {
        fail(`patterns.quickShortcuts[${sc.id}]: unknown topic "${sc.targetId}"`);
      }
      if (sc.targetType === 'syntax' && !syntaxIds.has(sc.targetId)) {
        fail(`patterns.quickShortcuts[${sc.id}]: unknown syntax "${sc.targetId}"`);
      }
    }
    for (const pat of patterns.commonPatterns ?? []) {
      if (!snippetIds.has(pat.snippetId)) fail(`patterns.commonPatterns[${pat.id}]: unknown snippet "${pat.snippetId}"`);
      if (!topicIds.has(pat.topicId)) fail(`patterns.commonPatterns[${pat.id}]: unknown topic "${pat.topicId}"`);
    }
    for (const g of patterns.glossary ?? []) {
      if (!topicIds.has(g.topicId)) fail(`patterns.glossary[${g.term}]: unknown topic "${g.topicId}"`);
    }
  }

  if (warnings.length > 0) {
    console.warn(`Warnings (${warnings.length}):\n  - ${warnings.join('\n  - ')}`);
  }

  if (errors.length > 0) {
    console.error(`Validation FAILED with ${errors.length} error(s):\n  - ${errors.join('\n  - ')}`);
    process.exit(1);
  }

  console.log(
    `Content validation PASSED:\n` +
      `  Categories:  ${categories.length}\n` +
      `  Topics:      ${topicIds.size}\n` +
      `  Projects:    ${projectIds.size}\n` +
      `  Syntax:      ${syntaxCount}\n` +
      `  Comparisons: ${compCount}\n` +
      `  Errors:      ${errEntries.length}\n` +
      `  Snippets:    ${snippetIds.size}`,
  );
}

main();
