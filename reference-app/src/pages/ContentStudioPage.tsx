import { useState } from 'react';
import { CheckCircle2, Download, FilePlus2, AlertCircle } from 'lucide-react';
import { useVault } from '@/context/VaultContext';
import { extractCodeBlocks, extractHeadings, serializeTopicMarkdown } from '@/lib/contentLoader';
import { downloadTextFile } from '@/lib/storage';
import {
  validateCategory,
  validateComparison,
  validateErrorEntry,
  validateSnippet,
  validateSyntax,
  validateTopic,
} from '@/lib/validation';
import type { Difficulty, TopicEntry } from '@/types/content';

type StudioTab = 'topic' | 'category' | 'syntax' | 'comparison' | 'error' | 'snippet';

const TOPIC_TEMPLATE = `## 1. What Is It?

**Quick Explanation:** Concise summary here.

**Deep Dive:** Detailed explanation here.

## 2. Why Does Rust Provide It?

Explain the motivation.

## 3. When Should I Use It?

- Use case 1

## 4. When Should I Avoid It?

- Anti-pattern 1

## 5. Basic Syntax

\`\`\`rust
// minimal example
\`\`\`

## 6. Detailed Syntax

Details.

## 7. Practical Examples

### [General Reference / Production Idiom] Production Pattern

\`\`\`rust
// practical example
\`\`\`

## 8. Line-by-Line Explanation

1. Explanation.

## 9. Common Mistakes

- Mistake 1

## 10. Compiler Errors and Solutions

- Error & fix.

## 11. Best Practices

- Best practice 1

## 12. Performance Considerations

Notes.

## 13. Security Considerations

Notes.

## 14. Production-Quality Usage

- **Beginner-friendly:** ...
- **Idiomatic:** ...
- **Production-ready:** ...

## 15. Related Topics

- Related links

## 16. Official Rust Documentation

- Official links`;

export function ContentStudioPage() {
  const {
    content,
    saveCustomCategory,
    saveCustomTopic,
    saveCustomSyntax,
    saveCustomComparison,
    saveCustomError,
    saveCustomSnippet,
  } = useVault();

  const [tab, setTab] = useState<StudioTab>('topic');
  const [errors, setErrors] = useState<string[]>([]);
  const [feedback, setFeedback] = useState<string | null>(null);

  // Topic fields
  const [tId, setTId] = useState('');
  const [tTitle, setTTitle] = useState('');
  const [tDesc, setTDesc] = useState('');
  const [tCat, setTCat] = useState(content.categories[0]?.id ?? 'rust-fundamentals');
  const [tDiff, setTDiff] = useState<Difficulty>('intermediate');
  const [tTags, setTTags] = useState('rust');
  const [tAliases, setTAliases] = useState('');
  const [tRelated, setTRelated] = useState('');
  const [tProjects, setTProjects] = useState('');
  const [tBody, setTBody] = useState(TOPIC_TEMPLATE);

  // Category fields
  const [cId, setCId] = useState('');
  const [cTitle, setCTitle] = useState('');
  const [cDesc, setCDesc] = useState('');

  // Syntax fields
  const [sId, setSId] = useState('');
  const [sTitle, setSTitle] = useState('');
  const [sCat, setSCat] = useState(content.categories[0]?.id ?? 'rust-fundamentals');
  const [sGroup, setSGroup] = useState('Fundamentals');
  const [sTemplate, setSTemplate] = useState('');
  const [sExample, setSExample] = useState('');
  const [sExpl, setSExpl] = useState('');
  const [sMistake, setSMistake] = useState('');
  const [sTopicId, setSTopicId] = useState(content.topics[0]?.id ?? '');

  // Snippet fields
  const [snId, setSnId] = useState('');
  const [snTitle, setSnTitle] = useState('');
  const [snCat, setSnCat] = useState(content.categories[0]?.id ?? 'rust-fundamentals');
  const [snDesc, setSnDesc] = useState('');
  const [snCode, setSnCode] = useState('');
  const [snExpl, setSnExpl] = useState('');
  const [snWhen, setSnWhen] = useState('');

  // Error fields
  const [eId, setEId] = useState('');
  const [eCode, setECode] = useState('');
  const [eTitle, setETitle] = useState('');
  const [eCat, setECat] = useState(content.categories[0]?.id ?? 'ownership-and-memory');
  const [eDiag, setEDiag] = useState('');
  const [eMeaning, setEMeaning] = useState('');
  const [eWhy, setEWhy] = useState('');
  const [eBad, setEBad] = useState('');
  const [eGood, setEGood] = useState('');
  const [eFix, setEFix] = useState('');

  // Comparison fields
  const [cmId, setCmId] = useState('');
  const [cmTitle, setCmTitle] = useState('');
  const [cmCat, setCmCat] = useState(content.categories[0]?.id ?? 'types-and-data-structures');
  const [cmLeft, setCmLeft] = useState('');
  const [cmRight, setCmRight] = useState('');
  const [cmDef, setCmDef] = useState('');
  const [cmSyntax, setCmSyntax] = useState('');

  const validCategoryIds = new Set(content.categories.map((c) => c.id));
  const validTopicIds = new Set(content.topics.map((t) => t.id));

  const clearStatus = () => {
    setErrors([]);
    setFeedback(null);
  };

  const handleSaveTopic = (exportFile: boolean) => {
    clearStatus();
    const entry: TopicEntry = {
      id: tId.trim(),
      title: tTitle.trim(),
      shortDescription: tDesc.trim(),
      category: tCat,
      difficulty: tDiff,
      tags: tTags.split(',').map((x) => x.trim()).filter(Boolean),
      aliases: tAliases.split(',').map((x) => x.trim()).filter(Boolean),
      prerequisites: [],
      related: tRelated.split(',').map((x) => x.trim()).filter(Boolean),
      projects: tProjects.split(',').map((x) => x.trim()).filter(Boolean),
      lastUpdated: new Date().toISOString().slice(0, 10),
      officialDocs: [{ title: 'The Rust Book', url: 'https://doc.rust-lang.org/book/' }],
      body: tBody,
      headings: extractHeadings(tBody),
      codeBlocks: extractCodeBlocks(tBody),
      isCustom: true,
    };
    const res = validateTopic(entry, validCategoryIds, validTopicIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomTopic(entry);
    if (exportFile) {
      downloadTextFile(`${entry.id}.md`, serializeTopicMarkdown(entry), 'text/markdown');
    }
    setFeedback(`Topic "${entry.title}" validated, saved to local vault, and indexed into Global Search.`);
  };

  const handleSaveCategory = () => {
    clearStatus();
    const cat = {
      id: cId.trim(),
      title: cTitle.trim(),
      description: cDesc.trim(),
      icon: 'BookOpen',
      order: content.categories.length + 1,
    };
    const res = validateCategory(cat, validCategoryIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomCategory(cat);
    setFeedback(`Category "${cat.title}" added to sidebar and filters.`);
  };

  const handleSaveSyntax = (exportFile: boolean) => {
    clearStatus();
    const entry = {
      id: sId.trim(),
      title: sTitle.trim(),
      category: sCat,
      group: sGroup.trim(),
      minimalTemplate: sTemplate,
      example: sExample,
      explanation: sExpl.trim(),
      commonMistake: sMistake.trim() || 'Check ownership and trait bounds.',
      topicId: sTopicId,
      tags: ['custom', sGroup.toLowerCase()],
    };
    const res = validateSyntax(entry, validCategoryIds, validTopicIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomSyntax(entry);
    if (exportFile) downloadTextFile(`${entry.id}.json`, JSON.stringify([entry], null, 2));
    setFeedback(`Syntax entry "${entry.title}" saved and indexed.`);
  };

  const handleSaveSnippet = (exportFile: boolean) => {
    clearStatus();
    const entry = {
      id: snId.trim(),
      title: snTitle.trim(),
      category: snCat,
      description: snDesc.trim() || snTitle.trim(),
      language: 'rust' as const,
      tags: ['custom'],
      code: snCode,
      explanation: snExpl.trim(),
      whenToUse: snWhen.trim() || 'Reusable project template',
      relatedTopics: [],
    };
    const res = validateSnippet(entry, validCategoryIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomSnippet(entry);
    if (exportFile) downloadTextFile(`${entry.id}.json`, JSON.stringify([entry], null, 2));
    setFeedback(`Snippet "${entry.title}" saved to Code Snippets and Search.`);
  };

  const handleSaveError = (exportFile: boolean) => {
    clearStatus();
    const entry = {
      id: eId.trim(),
      code: eCode.trim() || undefined,
      title: eTitle.trim(),
      category: eCat,
      diagnosticLabel: 'Representative rustc diagnostic',
      representativeDiagnostic: eDiag || eTitle,
      meaning: eMeaning.trim(),
      whyItHappens: eWhy.trim() || eMeaning.trim(),
      incorrectCode: eBad,
      correctedCode: eGood,
      fixExplanation: eFix.trim() || 'See corrected code.',
      relatedTopics: [],
      tags: ['custom'],
    };
    const res = validateErrorEntry(entry, validCategoryIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomError(entry);
    if (exportFile) downloadTextFile(`${entry.id}.json`, JSON.stringify([entry], null, 2));
    setFeedback(`Error recipe "${entry.title}" added to Error Cookbook and Search.`);
  };

  const handleSaveComparison = (exportFile: boolean) => {
    clearStatus();
    const entry = {
      id: cmId.trim(),
      title: cmTitle.trim(),
      category: cmCat,
      summary: cmDef.slice(0, 140),
      leftLabel: cmLeft.trim(),
      rightLabel: cmRight.trim(),
      definition: cmDef.trim(),
      comparisonTable: [{ aspect: 'Overview', left: cmLeft.trim(), right: cmRight.trim() }],
      syntaxExamples: cmSyntax,
      memoryAndOwnership: 'See definition.',
      performanceConsiderations: 'See definition.',
      recommendedUsage: 'Choose based on ownership and dispatch needs.',
      commonMistakes: 'Check ownership and bounds.',
      practicalExample: cmSyntax,
      relatedTopics: [],
      tags: ['custom'],
    };
    const res = validateComparison(entry, validCategoryIds);
    if (!res.valid) {
      setErrors(res.errors);
      return;
    }
    saveCustomComparison(entry);
    if (exportFile) downloadTextFile(`${entry.id}.json`, JSON.stringify([entry], null, 2));
    setFeedback(`Comparison "${entry.title}" added and indexed.`);
  };

  return (
    <div className="mx-auto max-w-4xl space-y-6">
      <div>
        <h1 className="flex items-center gap-2 text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
          <FilePlus2 className="h-6 w-6 text-orange-500" /> Content Studio & Schema Validator
        </h1>
        <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
          Validate new topics, categories, syntax, comparisons, errors, or snippets against the canonical schema, save
          to your local vault immediately, and export files for <code>reference-content/</code>.
        </p>
      </div>

      <div className="flex flex-wrap gap-2">
        {(
          [
            ['topic', 'New Topic (.md)'],
            ['category', 'New Category'],
            ['syntax', 'New Syntax'],
            ['comparison', 'New Comparison'],
            ['error', 'New Error Recipe'],
            ['snippet', 'New Snippet'],
          ] as const
        ).map(([k, label]) => (
          <button
            key={k}
            type="button"
            onClick={() => {
              setTab(k);
              clearStatus();
            }}
            className={`rounded-lg border px-3 py-1.5 text-xs font-medium ${
              tab === k
                ? 'border-orange-500 bg-orange-500/15 text-orange-600 dark:text-orange-300'
                : 'border-slate-200 bg-white text-slate-600 dark:border-slate-800 dark:bg-[#0f1523] dark:text-slate-300'
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {errors.length > 0 ? (
        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-xs text-rose-700 dark:text-rose-200">
          <div className="mb-1 flex items-center gap-1.5 font-semibold">
            <AlertCircle className="h-4 w-4" /> Schema Validation Failed
          </div>
          <ul className="list-disc space-y-1 pl-5">
            {errors.map((err) => (
              <li key={err}>{err}</li>
            ))}
          </ul>
        </div>
      ) : null}

      {feedback ? (
        <div className="flex items-center gap-2 rounded-xl border border-emerald-500/40 bg-emerald-500/10 p-4 text-xs font-medium text-emerald-700 dark:text-emerald-200">
          <CheckCircle2 className="h-4 w-4 shrink-0" /> {feedback}
        </div>
      ) : null}

      <div className="space-y-4 rounded-xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
        {tab === 'topic' ? (
          <>
            <div className="grid gap-3 sm:grid-cols-2">
              <input
                value={tId}
                onChange={(e) => setTId(e.target.value)}
                placeholder="id (kebab-case, e.g. pin-and-unpin)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={tTitle}
                onChange={(e) => setTTitle(e.target.value)}
                placeholder="Topic Title"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={tCat}
                onChange={(e) => setTCat(e.target.value)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title}
                  </option>
                ))}
              </select>
              <select
                value={tDiff}
                onChange={(e) => setTDiff(e.target.value as Difficulty)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                <option value="beginner">beginner</option>
                <option value="intermediate">intermediate</option>
                <option value="advanced">advanced</option>
              </select>
            </div>
            <input
              value={tDesc}
              onChange={(e) => setTDesc(e.target.value)}
              placeholder="Short description (1-2 sentences)"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="grid gap-3 sm:grid-cols-2">
              <input
                value={tTags}
                onChange={(e) => setTTags(e.target.value)}
                placeholder="Tags (comma-separated)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={tAliases}
                onChange={(e) => setTAliases(e.target.value)}
                placeholder="Aliases (comma-separated)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={tRelated}
                onChange={(e) => setTRelated(e.target.value)}
                placeholder="Related topic IDs (comma-separated)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={tProjects}
                onChange={(e) => setTProjects(e.target.value)}
                placeholder="Source project IDs (e.g. 15_async_and_concurrency)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
            </div>
            <textarea
              rows={10}
              value={tBody}
              onChange={(e) => setTBody(e.target.value)}
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                onClick={() => handleSaveTopic(false)}
                className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white hover:bg-orange-500"
              >
                Save to Local Vault
              </button>
              <button
                type="button"
                onClick={() => handleSaveTopic(true)}
                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-4 py-2 text-xs font-medium dark:border-slate-700"
              >
                <Download className="h-3.5 w-3.5" /> Save & Export Canonical .md
              </button>
            </div>
          </>
        ) : tab === 'category' ? (
          <>
            <input
              value={cId}
              onChange={(e) => setCId(e.target.value)}
              placeholder="Category id (kebab-case, e.g. embedded-rust)"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={cTitle}
              onChange={(e) => setCTitle(e.target.value)}
              placeholder="Category Title"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <textarea
              rows={3}
              value={cDesc}
              onChange={(e) => setCDesc(e.target.value)}
              placeholder="Category description..."
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <button
              type="button"
              onClick={handleSaveCategory}
              className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white hover:bg-orange-500"
            >
              Add Category
            </button>
          </>
        ) : tab === 'syntax' ? (
          <>
            <div className="grid gap-3 sm:grid-cols-2">
              <input
                value={sId}
                onChange={(e) => setSId(e.target.value)}
                placeholder="Syntax id (e.g. syntax-pin)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={sTitle}
                onChange={(e) => setSTitle(e.target.value)}
                placeholder="Title"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={sCat}
                onChange={(e) => setSCat(e.target.value)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title}
                  </option>
                ))}
              </select>
              <input
                value={sGroup}
                onChange={(e) => setSGroup(e.target.value)}
                placeholder="Group (e.g. Advanced Rust)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={sTopicId}
                onChange={(e) => setSTopicId(e.target.value)}
                className="sm:col-span-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.topics.map((t) => (
                  <option key={t.id} value={t.id}>
                    Linked topic: {t.title}
                  </option>
                ))}
              </select>
            </div>
            <textarea
              rows={2}
              value={sTemplate}
              onChange={(e) => setSTemplate(e.target.value)}
              placeholder="Minimal syntax template"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <textarea
              rows={4}
              value={sExample}
              onChange={(e) => setSExample(e.target.value)}
              placeholder="Realistic Rust example"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={sExpl}
              onChange={(e) => setSExpl(e.target.value)}
              placeholder="Explanation"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={sMistake}
              onChange={(e) => setSMistake(e.target.value)}
              placeholder="Common mistake"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => handleSaveSyntax(false)}
                className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white"
              >
                Save Syntax Entry
              </button>
              <button
                type="button"
                onClick={() => handleSaveSyntax(true)}
                className="rounded-lg border border-slate-200 px-4 py-2 text-xs font-medium dark:border-slate-700"
              >
                Save & Export JSON
              </button>
            </div>
          </>
        ) : tab === 'comparison' ? (
          <>
            <div className="grid gap-3 sm:grid-cols-2">
              <input
                value={cmId}
                onChange={(e) => setCmId(e.target.value)}
                placeholder="Comparison id (e.g. cow-vs-string)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={cmTitle}
                onChange={(e) => setCmTitle(e.target.value)}
                placeholder="Title (e.g. Cow<str> vs String)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={cmLeft}
                onChange={(e) => setCmLeft(e.target.value)}
                placeholder="Left label"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={cmRight}
                onChange={(e) => setCmRight(e.target.value)}
                placeholder="Right label"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={cmCat}
                onChange={(e) => setCmCat(e.target.value)}
                className="sm:col-span-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title}
                  </option>
                ))}
              </select>
            </div>
            <textarea
              rows={3}
              value={cmDef}
              onChange={(e) => setCmDef(e.target.value)}
              placeholder="Definition & key trade-offs"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <textarea
              rows={4}
              value={cmSyntax}
              onChange={(e) => setCmSyntax(e.target.value)}
              placeholder="Rust syntax examples"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => handleSaveComparison(false)}
                className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white"
              >
                Save Comparison
              </button>
              <button
                type="button"
                onClick={() => handleSaveComparison(true)}
                className="rounded-lg border border-slate-200 px-4 py-2 text-xs font-medium dark:border-slate-700"
              >
                Save & Export JSON
              </button>
            </div>
          </>
        ) : tab === 'error' ? (
          <>
            <div className="grid gap-3 sm:grid-cols-3">
              <input
                value={eId}
                onChange={(e) => setEId(e.target.value)}
                placeholder="Error id (e.g. err-e0106)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={eCode}
                onChange={(e) => setECode(e.target.value)}
                placeholder="Error code (e.g. E0106)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={eCat}
                onChange={(e) => setECat(e.target.value)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title}
                  </option>
                ))}
              </select>
            </div>
            <input
              value={eTitle}
              onChange={(e) => setETitle(e.target.value)}
              placeholder="Error title"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <textarea
              rows={2}
              value={eDiag}
              onChange={(e) => setEDiag(e.target.value)}
              placeholder="Representative rustc diagnostic"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={eMeaning}
              onChange={(e) => setEMeaning(e.target.value)}
              placeholder="What does it mean?"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={eWhy}
              onChange={(e) => setEWhy(e.target.value)}
              placeholder="Why does it happen?"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="grid gap-3 sm:grid-cols-2">
              <textarea
                rows={4}
                value={eBad}
                onChange={(e) => setEBad(e.target.value)}
                placeholder="Incorrect Rust code"
                className="rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <textarea
                rows={4}
                value={eGood}
                onChange={(e) => setEGood(e.target.value)}
                placeholder="Corrected Rust code"
                className="rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
              />
            </div>
            <input
              value={eFix}
              onChange={(e) => setEFix(e.target.value)}
              placeholder="Fix explanation"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => handleSaveError(false)}
                className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white"
              >
                Save Error Recipe
              </button>
              <button
                type="button"
                onClick={() => handleSaveError(true)}
                className="rounded-lg border border-slate-200 px-4 py-2 text-xs font-medium dark:border-slate-700"
              >
                Save & Export JSON
              </button>
            </div>
          </>
        ) : (
          <>
            <div className="grid gap-3 sm:grid-cols-2">
              <input
                value={snId}
                onChange={(e) => setSnId(e.target.value)}
                placeholder="Snippet id (e.g. snippet-graceful-shutdown)"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <input
                value={snTitle}
                onChange={(e) => setSnTitle(e.target.value)}
                placeholder="Snippet Title"
                className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              />
              <select
                value={snCat}
                onChange={(e) => setSnCat(e.target.value)}
                className="sm:col-span-2 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                {content.categories.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title}
                  </option>
                ))}
              </select>
            </div>
            <input
              value={snDesc}
              onChange={(e) => setSnDesc(e.target.value)}
              placeholder="Short description"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <textarea
              rows={6}
              value={snCode}
              onChange={(e) => setSnCode(e.target.value)}
              placeholder="Complete Rust code..."
              className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={snExpl}
              onChange={(e) => setSnExpl(e.target.value)}
              placeholder="Explanation"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <input
              value={snWhen}
              onChange={(e) => setSnWhen(e.target.value)}
              placeholder="When to use it"
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => handleSaveSnippet(false)}
                className="rounded-lg bg-orange-600 px-4 py-2 text-xs font-semibold text-white"
              >
                Save Snippet
              </button>
              <button
                type="button"
                onClick={() => handleSaveSnippet(true)}
                className="rounded-lg border border-slate-200 px-4 py-2 text-xs font-medium dark:border-slate-700"
              >
                Save & Export JSON
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
