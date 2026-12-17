import MiniSearch from 'minisearch';
import type { VaultContent } from '@/lib/contentLoader';
import type { Difficulty, PersonalNote } from '@/types/content';

export type SearchDocType =
  | 'topic'
  | 'syntax'
  | 'comparison'
  | 'error'
  | 'snippet'
  | 'project'
  | 'note';

export interface SearchDocument {
  key: string; // e.g. "topic:traits-and-generics"
  type: SearchDocType;
  id: string;
  title: string;
  subtitle: string;
  category: string;
  difficulty?: Difficulty;
  projects: string[];
  tags: string[];
  aliases: string[];
  keywords: string;
  code: string;
  body: string;
  url: string;
}

export interface SearchMatchResult {
  doc: SearchDocument;
  score: number;
  terms: string[];
  matchingSnippet: string | null;
}

export interface SearchFilters {
  type?: SearchDocType | 'all';
  category?: string;
  project?: string;
  difficulty?: Difficulty | 'all';
}

export function buildSearchDocuments(content: VaultContent, notes: PersonalNote[]): SearchDocument[] {
  const docs: SearchDocument[] = [];

  for (const t of content.topics) {
    docs.push({
      key: `topic:${t.id}`,
      type: 'topic',
      id: t.id,
      title: t.title,
      subtitle: t.shortDescription,
      category: t.category,
      difficulty: t.difficulty,
      projects: t.projects,
      tags: t.tags,
      aliases: t.aliases,
      keywords: [...t.tags, ...t.aliases].join(' '),
      code: t.codeBlocks.join('\n\n'),
      body: t.body.replace(/```[\s\S]*?```/g, ''),
      url: `/topics/${t.id}`,
    });
  }

  for (const s of content.syntax) {
    docs.push({
      key: `syntax:${s.id}`,
      type: 'syntax',
      id: s.id,
      title: s.title,
      subtitle: s.explanation,
      category: s.category,
      projects: s.sourceProject ? [s.sourceProject] : [],
      tags: s.tags,
      aliases: [s.group],
      keywords: `${s.group} ${s.tags.join(' ')}`,
      code: `${s.minimalTemplate}\n${s.example}`,
      body: `${s.explanation}\n${s.commonMistake}`,
      url: `/syntax#${s.id}`,
    });
  }

  for (const c of content.comparisons) {
    docs.push({
      key: `comparison:${c.id}`,
      type: 'comparison',
      id: c.id,
      title: c.title,
      subtitle: c.summary,
      category: c.category,
      projects: [],
      tags: c.tags,
      aliases: [c.leftLabel, c.rightLabel, c.thirdLabel ?? ''].filter(Boolean),
      keywords: c.tags.join(' '),
      code: `${c.syntaxExamples}\n${c.practicalExample}`,
      body: `${c.definition} ${c.recommendedUsage} ${c.commonMistakes}`,
      url: `/comparisons/${c.id}`,
    });
  }

  for (const e of content.errors) {
    docs.push({
      key: `error:${e.id}`,
      type: 'error',
      id: e.id,
      title: e.code ? `${e.code}: ${e.title}` : e.title,
      subtitle: e.meaning,
      category: e.category,
      projects: [],
      tags: e.tags,
      aliases: e.code ? [e.code] : [],
      keywords: `${e.code ?? ''} ${e.tags.join(' ')}`,
      code: `${e.representativeDiagnostic}\n${e.incorrectCode}\n${e.correctedCode}`,
      body: `${e.meaning} ${e.whyItHappens} ${e.fixExplanation}`,
      url: `/errors/${e.id}`,
    });
  }

  for (const sn of content.snippets) {
    docs.push({
      key: `snippet:${sn.id}`,
      type: 'snippet',
      id: sn.id,
      title: sn.title,
      subtitle: sn.description,
      category: sn.category,
      projects: sn.sourceProject ? [sn.sourceProject] : [],
      tags: sn.tags,
      aliases: [],
      keywords: sn.tags.join(' '),
      code: sn.code,
      body: `${sn.explanation} ${sn.whenToUse}`,
      url: `/snippets#${sn.id}`,
    });
  }

  for (const p of content.projects) {
    const fileNames = p.files.map((f) => f.relativePath).join(' ');
    const deps = p.dependencies.map((d) => d.name).join(' ');
    const excerpts = Object.values(p.guide?.fileGuides ?? {})
      .flatMap((fg) => fg.excerpts.map((ex) => ex.code))
      .join('\n');
    const symbols = Object.values(p.guide?.fileGuides ?? {})
      .flatMap((fg) => fg.symbols)
      .join(' ');
    docs.push({
      key: `project:${p.id}`,
      type: 'project',
      id: p.id,
      title: `Lesson ${String(p.lessonNumber).padStart(2, '0')}: ${p.title}`,
      subtitle: p.guide?.description ?? p.readmeSummary,
      category: p.lessonNumber >= 16 ? 'rust-backend-development' : p.lessonNumber >= 15 ? 'async-and-concurrency' : 'rust-fundamentals',
      projects: [p.id],
      tags: p.dependencies.map((d) => d.name),
      aliases: [p.packageName, p.id],
      keywords: `${p.packageName} ${fileNames} ${deps} ${symbols}`,
      code: excerpts,
      body: `${p.guide?.description ?? ''} ${p.readmeSummary}`,
      url: `/projects/${p.id}`,
    });
  }

  for (const n of notes) {
    docs.push({
      key: `note:${n.id}`,
      type: 'note',
      id: n.id,
      title: `Note: ${n.title}`,
      subtitle: n.body.slice(0, 140),
      category: 'personal-notes',
      projects: n.targetType === 'project' ? [n.targetId] : [],
      tags: n.tags,
      aliases: [],
      keywords: n.tags.join(' '),
      code: '',
      body: n.body,
      url: '/notes',
    });
  }

  return docs;
}

export class RustVaultSearchIndex {
  private mini: MiniSearch<SearchDocument>;
  private docMap: Map<string, SearchDocument>;

  constructor(docs: SearchDocument[]) {
    this.docMap = new Map(docs.map((d) => [d.key, d]));
    this.mini = new MiniSearch<SearchDocument>({
      idField: 'key',
      fields: ['title', 'aliases', 'tags', 'keywords', 'subtitle', 'code', 'body'],
      storeFields: ['key'],
      searchOptions: {
        boost: { title: 5, aliases: 4, tags: 3, keywords: 2.5, subtitle: 2, code: 1.8, body: 1 },
        prefix: true,
        fuzzy: 0.2,
      },
    });
    this.mini.addAll(docs);
  }

  search(query: string, filters: SearchFilters = {}): SearchMatchResult[] {
    const trimmed = query.trim();
    if (!trimmed) return [];

    const rawResults = this.mini.search(trimmed);
    const out: SearchMatchResult[] = [];

    for (const r of rawResults) {
      const doc = this.docMap.get(r.id);
      if (!doc) continue;
      if (filters.type && filters.type !== 'all' && doc.type !== filters.type) continue;
      if (filters.category && filters.category !== 'all' && doc.category !== filters.category) continue;
      if (filters.project && filters.project !== 'all' && !doc.projects.includes(filters.project)) continue;
      if (filters.difficulty && filters.difficulty !== 'all' && doc.difficulty !== filters.difficulty) continue;

      const matchingSnippet = findMatchingCodeSnippet(doc.code, r.terms.length ? r.terms : trimmed.split(/\s+/));
      out.push({
        doc,
        score: r.score,
        terms: r.terms,
        matchingSnippet,
      });
    }

    return out;
  }

  suggest(query: string, limit = 6): string[] {
    const trimmed = query.trim();
    if (!trimmed) return [];
    return this.mini
      .autoSuggest(trimmed, { fuzzy: 0.2 })
      .slice(0, limit)
      .map((s) => s.suggestion);
  }
}

function findMatchingCodeSnippet(code: string, terms: string[]): string | null {
  if (!code.trim()) return null;
  const lines = code.split(/\r?\n/);
  const lowerTerms = terms.map((t) => t.toLowerCase()).filter((t) => t.length >= 2);
  if (lowerTerms.length === 0) return null;

  for (let i = 0; i < lines.length; i += 1) {
    const lineLower = (lines[i] ?? '').toLowerCase();
    if (lowerTerms.some((term) => lineLower.includes(term))) {
      const start = Math.max(0, i - 1);
      const end = Math.min(lines.length, i + 3);
      return lines.slice(start, end).join('\n');
    }
  }
  return null;
}
