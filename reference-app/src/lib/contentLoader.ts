import { parse as parseYaml } from 'yaml';
import type {
  Category,
  ComparisonEntry,
  CustomContentBundle,
  ErrorEntry,
  PatternsBundle,
  ProjectEntry,
  ProjectGuide,
  SnippetEntry,
  SyntaxEntry,
  TopicEntry,
  TopicFrontmatter,
  TopicSectionHeading,
} from '@/types/content';

const topicModules = import.meta.glob('@content/topics/*.md', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>;

const syntaxModules = import.meta.glob('@content/syntax/*.json', {
  import: 'default',
  eager: true,
}) as Record<string, SyntaxEntry[]>;

const comparisonModules = import.meta.glob('@content/comparisons/*.json', {
  import: 'default',
  eager: true,
}) as Record<string, ComparisonEntry[]>;

const errorModules = import.meta.glob('@content/errors/*.json', {
  import: 'default',
  eager: true,
}) as Record<string, ErrorEntry[]>;

const snippetModules = import.meta.glob('@content/snippets/*.json', {
  import: 'default',
  eager: true,
}) as Record<string, SnippetEntry[]>;

const categoriesJson = import.meta.glob('@content/categories.json', {
  import: 'default',
  eager: true,
}) as Record<string, Category[]>;

const patternsJson = import.meta.glob('@content/patterns/patterns.json', {
  import: 'default',
  eager: true,
}) as Record<string, PatternsBundle>;

const projectIndexJson = import.meta.glob('@content/projects/generated-index.json', {
  import: 'default',
  eager: true,
}) as Record<string, { projects: ProjectEntry[] }>;

const projectGuidesJson = import.meta.glob('@content/projects/project-guides.json', {
  import: 'default',
  eager: true,
}) as Record<string, Record<string, ProjectGuide>>;

export function slugifyHeading(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, '')
    .trim()
    .replace(/\s+/g, '-');
}

export function extractHeadings(markdown: string): TopicSectionHeading[] {
  const headings: TopicSectionHeading[] = [];
  const lines = markdown.split(/\r?\n/);
  let inFence = false;
  for (const line of lines) {
    if (line.trim().startsWith('```')) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    const m = /^(#{2,3})\s+(.+)$/.exec(line);
    if (m && m[1] && m[2]) {
      const text = m[2].trim();
      headings.push({
        level: m[1].length,
        text,
        id: slugifyHeading(text),
      });
    }
  }
  return headings;
}

export function extractCodeBlocks(markdown: string): string[] {
  const blocks: string[] = [];
  const re = /```[a-zA-Z0-9_-]*\r?\n([\s\S]*?)\r?\n```/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(markdown)) !== null) {
    if (m[1]) blocks.push(m[1]);
  }
  return blocks;
}

export function parseTopicMarkdown(raw: string): TopicEntry | null {
  const m = /^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/.exec(raw);
  if (!m || !m[1] || m[2] === undefined) return null;
  const frontmatter = parseYaml(m[1]) as Partial<TopicFrontmatter>;
  if (!frontmatter.id || !frontmatter.title) return null;
  const body = m[2].trim();
  return {
    id: frontmatter.id,
    title: frontmatter.title,
    shortDescription: frontmatter.shortDescription ?? '',
    category: frontmatter.category ?? 'rust-fundamentals',
    difficulty: frontmatter.difficulty ?? 'beginner',
    tags: frontmatter.tags ?? [],
    aliases: frontmatter.aliases ?? [],
    prerequisites: frontmatter.prerequisites ?? [],
    related: frontmatter.related ?? [],
    projects: frontmatter.projects ?? [],
    lastUpdated: frontmatter.lastUpdated ?? '2026-12-17',
    officialDocs: frontmatter.officialDocs ?? [],
    body,
    headings: extractHeadings(body),
    codeBlocks: extractCodeBlocks(body),
  };
}

export function serializeTopicMarkdown(topic: TopicEntry): string {
  const lines = [
    '---',
    `id: ${topic.id}`,
    `title: ${JSON.stringify(topic.title)}`,
    `shortDescription: ${JSON.stringify(topic.shortDescription)}`,
    `category: ${topic.category}`,
    `difficulty: ${topic.difficulty}`,
    'tags:',
    ...topic.tags.map((t) => `  - ${t}`),
    'aliases:',
    ...(topic.aliases.length ? topic.aliases.map((a) => `  - ${a}`) : ['  []']),
    'prerequisites:',
    ...(topic.prerequisites.length ? topic.prerequisites.map((p) => `  - ${p}`) : []),
    'related:',
    ...(topic.related.length ? topic.related.map((r) => `  - ${r}`) : []),
    'projects:',
    ...(topic.projects.length ? topic.projects.map((p) => `  - ${p}`) : []),
    `lastUpdated: ${JSON.stringify(topic.lastUpdated)}`,
    'officialDocs:',
    ...topic.officialDocs.flatMap((d) => [`  - title: ${JSON.stringify(d.title)}`, `    url: ${d.url}`]),
    '---',
    '',
    topic.body,
    '',
  ];
  return lines.join('\n');
}

function mergeById<T extends { id: string }>(base: T[], custom: T[]): T[] {
  const map = new Map<string, T>();
  for (const item of base) map.set(item.id, item);
  for (const item of custom) map.set(item.id, { ...item, isCustom: true });
  return Array.from(map.values());
}

export interface VaultContent {
  categories: Category[];
  topics: TopicEntry[];
  syntax: SyntaxEntry[];
  comparisons: ComparisonEntry[];
  errors: ErrorEntry[];
  snippets: SnippetEntry[];
  projects: ProjectEntry[];
  patterns: PatternsBundle;
}

export function loadVaultContent(custom: CustomContentBundle): VaultContent {
  const baseCategories = Object.values(categoriesJson).flat();
  const categories = mergeById(baseCategories, custom.categories).sort((a, b) => a.order - b.order);

  const baseTopics: TopicEntry[] = [];
  for (const raw of Object.values(topicModules)) {
    const parsed = parseTopicMarkdown(raw);
    if (parsed) baseTopics.push(parsed);
  }

  const normalizedCustomTopics = custom.topics.map((t) => ({
    ...t,
    headings: t.headings?.length ? t.headings : extractHeadings(t.body),
    codeBlocks: t.codeBlocks?.length ? t.codeBlocks : extractCodeBlocks(t.body),
    isCustom: true,
  }));

  const topics = mergeById(baseTopics, normalizedCustomTopics);
  const baseSyntax = Object.values(syntaxModules).flat();
  const syntax = mergeById(baseSyntax, custom.syntax);

  const baseComparisons = Object.values(comparisonModules).flat();
  const comparisons = mergeById(baseComparisons, custom.comparisons);

  const baseErrors = Object.values(errorModules).flat();
  const errors = mergeById(baseErrors, custom.errors);

  const baseSnippets = Object.values(snippetModules).flat();
  const snippets = mergeById(baseSnippets, custom.snippets);

  const rawProjects = Object.values(projectIndexJson)[0]?.projects ?? [];
  const guides = Object.values(projectGuidesJson)[0] ?? {};
  const projects: ProjectEntry[] = rawProjects
    .map((p) => ({
      ...p,
      guide: guides[p.id],
    }))
    .sort((a, b) => a.lessonNumber - b.lessonNumber);

  const patterns = Object.values(patternsJson)[0] ?? {
    quickShortcuts: [],
    commonPatterns: [],
    glossary: [],
  };

  return {
    categories,
    topics,
    syntax,
    comparisons,
    errors,
    snippets,
    projects,
    patterns,
  };
}
