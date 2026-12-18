import { useState } from 'react';
import { Link } from 'react-router-dom';
import {
  Bookmark,
  CheckCircle2,
  Clock,
  Download,
  Heart,
  Pencil,
  RotateCcw,
  Search,
  StickyNote,
  Trash2,
  Upload,
} from 'lucide-react';
import { Badge, DifficultyBadge } from '@/components/ui/Badge';
import { useVault } from '@/context/VaultContext';
import { downloadTextFile } from '@/lib/storage';
import { validateCustomBundle } from '@/lib/validation';
import type { PersonalNote } from '@/types/content';

export function BookmarksPage() {
  const { content, pkm, toggleBookmark, toggleFavoriteSnippet } = useVault();
  const bookmarkedTopics = content.topics.filter((t) => pkm.bookmarks.includes(t.id));
  const favoriteSnippets = content.snippets.filter((s) => pkm.favoriteSnippets.includes(s.id));

  const exportBookmarks = () => {
    downloadTextFile(
      'rustvault-bookmarks.json',
      JSON.stringify(
        {
          exportedAt: new Date().toISOString(),
          bookmarkedTopics: bookmarkedTopics.map((t) => ({ id: t.id, title: t.title, category: t.category })),
          favoriteSnippets: favoriteSnippets.map((s) => ({ id: s.id, title: s.title, category: s.category })),
          topicStatuses: pkm.topicStatuses,
        },
        null,
        2,
      ),
    );
  };

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200 pb-4 dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
            Bookmarks & Favorites
          </h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Stored locally in your browser with zero backend required.
          </p>
        </div>
        <button
          type="button"
          onClick={exportBookmarks}
          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
        >
          <Download className="h-3.5 w-3.5 text-orange-500" /> Export Bookmarks
        </button>
      </div>

      <section className="space-y-3">
        <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
          <Bookmark className="h-4 w-4 text-orange-500" /> Bookmarked Topics ({bookmarkedTopics.length})
        </h2>
        {bookmarkedTopics.length === 0 ? (
          <div className="rounded-xl border border-dashed border-slate-300 p-6 text-center text-xs text-slate-500 dark:border-slate-700">
            No bookmarked topics yet. Open any topic and click <strong>Bookmark</strong>.
          </div>
        ) : (
          <div className="grid gap-3 md:grid-cols-2">
            {bookmarkedTopics.map((t) => (
              <div
                key={t.id}
                className="flex items-start justify-between gap-3 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]"
              >
                <div>
                  <DifficultyBadge difficulty={t.difficulty} />
                  <Link to={`/topics/${t.id}`} className="mt-1.5 block font-semibold hover:text-orange-500">
                    {t.title}
                  </Link>
                  <p className="mt-1 text-xs text-slate-500">{t.shortDescription}</p>
                </div>
                <button
                  type="button"
                  onClick={() => toggleBookmark(t.id)}
                  className="text-orange-500 hover:text-rose-500"
                  aria-label="Remove bookmark"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="space-y-3">
        <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
          <Heart className="h-4 w-4 text-rose-500" /> Favorite Snippets ({favoriteSnippets.length})
        </h2>
        {favoriteSnippets.length === 0 ? (
          <div className="rounded-xl border border-dashed border-slate-300 p-6 text-center text-xs text-slate-500 dark:border-slate-700">
            No favorite snippets yet. Visit <Link to="/snippets" className="text-orange-500 underline">Code Snippets</Link> to favorite templates.
          </div>
        ) : (
          <div className="grid gap-3 md:grid-cols-2">
            {favoriteSnippets.map((s) => (
              <div
                key={s.id}
                className="flex items-start justify-between gap-3 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]"
              >
                <div>
                  <Badge variant="accent">{s.language}</Badge>
                  <Link to={`/snippets#${s.id}`} className="mt-1.5 block font-semibold hover:text-orange-500">
                    {s.title}
                  </Link>
                  <p className="mt-1 text-xs text-slate-500">{s.description}</p>
                </div>
                <button
                  type="button"
                  onClick={() => toggleFavoriteSnippet(s.id)}
                  className="text-rose-500"
                  aria-label="Remove favorite snippet"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

export function RecentPage() {
  const { pkm, content } = useVault();
  const understoodTopics = content.topics.filter((t) => pkm.topicStatuses[t.id] === 'understood');
  const revisionTopics = content.topics.filter((t) => pkm.topicStatuses[t.id] === 'revision');

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
          Recently Viewed & Study Progress
        </h1>
        <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
          Your active reading history and topics marked as understood or for revision.
        </p>
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <h2 className="mb-2.5 flex items-center gap-1.5 text-sm font-semibold text-emerald-600 dark:text-emerald-400">
            <CheckCircle2 className="h-4 w-4" /> Understood ({understoodTopics.length})
          </h2>
          {understoodTopics.length === 0 ? (
            <p className="text-xs text-slate-500">Mark topics as understood from any Topic page.</p>
          ) : (
            <ul className="space-y-1.5 text-xs">
              {understoodTopics.map((t) => (
                <li key={t.id}>
                  <Link to={`/topics/${t.id}`} className="font-medium text-slate-700 hover:text-orange-500 dark:text-slate-200">
                    {t.title}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <h2 className="mb-2.5 flex items-center gap-1.5 text-sm font-semibold text-amber-600 dark:text-amber-400">
            <RotateCcw className="h-4 w-4" /> Marked for Revision ({revisionTopics.length})
          </h2>
          {revisionTopics.length === 0 ? (
            <p className="text-xs text-slate-500">Mark topics for revision to build a review queue.</p>
          ) : (
            <ul className="space-y-1.5 text-xs">
              {revisionTopics.map((t) => (
                <li key={t.id}>
                  <Link to={`/topics/${t.id}`} className="font-medium text-slate-700 hover:text-orange-500 dark:text-slate-200">
                    {t.title}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>

      <section className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
        <h2 className="mb-3 flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
          <Clock className="h-4 w-4 text-orange-500" /> View History ({pkm.recentlyViewed.length})
        </h2>
        {pkm.recentlyViewed.length === 0 ? (
          <p className="text-xs text-slate-500">No items viewed yet.</p>
        ) : (
          <div className="divide-y divide-slate-100 dark:divide-slate-800">
            {pkm.recentlyViewed.map((item) => (
              <Link
                key={`${item.kind}-${item.id}`}
                to={item.url}
                className="flex items-center justify-between py-2.5 text-xs hover:text-orange-500"
              >
                <span className="flex items-center gap-2.5 font-medium">
                  <Badge variant="accent">{item.kind}</Badge>
                  <span>{item.title}</span>
                </span>
                <span className="text-slate-400">{new Date(item.viewedAt).toLocaleString()}</span>
              </Link>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

export function NotesPage() {
  const { pkm, content, upsertNote, deleteNote } = useVault();
  const [search, setSearch] = useState('');
  const [editingId, setEditingId] = useState<string | undefined>(undefined);
  const [title, setTitle] = useState('');
  const [body, setBody] = useState('');
  const [targetType, setTargetType] = useState<PersonalNote['targetType']>('general');
  const [targetId, setTargetId] = useState('');
  const [tagsText, setTagsText] = useState('');

  const q = search.trim().toLowerCase();
  const filteredNotes = pkm.notes.filter(
    (n) =>
      !q ||
      n.title.toLowerCase().includes(q) ||
      n.body.toLowerCase().includes(q) ||
      n.tags.some((t) => t.toLowerCase().includes(q)),
  );

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    if (!title.trim() || !body.trim()) return;
    upsertNote({
      id: editingId,
      title: title.trim(),
      body: body.trim(),
      targetType,
      targetId: targetId.trim() || 'general',
      tags: tagsText
        .split(',')
        .map((t) => t.trim().toLowerCase())
        .filter(Boolean),
    });
    setEditingId(undefined);
    setTitle('');
    setBody('');
    setTargetType('general');
    setTargetId('');
    setTagsText('');
  };

  const startEdit = (n: PersonalNote) => {
    setEditingId(n.id);
    setTitle(n.title);
    setBody(n.body);
    setTargetType(n.targetType);
    setTargetId(n.targetId);
    setTagsText(n.tags.join(', '));
  };

  const exportNotes = (format: 'json' | 'md') => {
    if (format === 'json') {
      downloadTextFile('rustvault-notes.json', JSON.stringify(pkm.notes, null, 2));
    } else {
      const md = pkm.notes
        .map((n) => `# ${n.title}\n\n- Target: ${n.targetType}:${n.targetId}\n- Tags: ${n.tags.join(', ')}\n- Updated: ${n.updatedAt}\n\n${n.body}\n`)
        .join('\n---\n\n');
      downloadTextFile('rustvault-notes.md', md, 'text/markdown');
    }
  };

  return (
    <div className="mx-auto max-w-5xl space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200 pb-4 dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">My Notes</h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            Personal Rust notes indexed directly into Global Search (Ctrl+K).
          </p>
        </div>

        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => exportNotes('json')}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium dark:border-slate-700 dark:bg-[#0f1523]"
          >
            <Download className="h-3.5 w-3.5 text-orange-500" /> Export JSON
          </button>
          <button
            type="button"
            onClick={() => exportNotes('md')}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium dark:border-slate-700 dark:bg-[#0f1523]"
          >
            <Download className="h-3.5 w-3.5 text-sky-500" /> Export Markdown
          </button>
        </div>
      </div>

      <form
        onSubmit={handleSave}
        className="space-y-3 rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]"
      >
        <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
          <StickyNote className="h-4 w-4 text-orange-500" /> {editingId ? 'Edit Note' : 'New Personal Note'}
        </h2>
        <div className="grid gap-3 sm:grid-cols-3">
          <input
            type="text"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="Note title..."
            required
            className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
          />
          <select
            value={targetType}
            onChange={(e) => setTargetType(e.target.value as PersonalNote['targetType'])}
            className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs dark:border-slate-700 dark:bg-slate-900"
          >
            <option value="general">General Note</option>
            <option value="topic">Topic</option>
            <option value="project">Project</option>
            <option value="error">Error Recipe</option>
            <option value="comparison">Comparison</option>
          </select>
          <select
            value={targetId}
            onChange={(e) => setTargetId(e.target.value)}
            disabled={targetType === 'general'}
            className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs disabled:opacity-50 dark:border-slate-700 dark:bg-slate-900"
          >
            <option value="">Link item (optional)</option>
            {targetType === 'topic' &&
              content.topics.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.title}
                </option>
              ))}
            {targetType === 'project' &&
              content.projects.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.id}
                </option>
              ))}
            {targetType === 'error' &&
              content.errors.map((err) => (
                <option key={err.id} value={err.id}>
                  {err.title}
                </option>
              ))}
            {targetType === 'comparison' &&
              content.comparisons.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.title}
                </option>
              ))}
          </select>
        </div>
        <textarea
          rows={4}
          value={body}
          onChange={(e) => setBody(e.target.value)}
          placeholder="Capture insights, borrow checker fixes, or backend patterns..."
          required
          className="w-full rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
        />
        <div className="flex flex-wrap items-center justify-between gap-2">
          <input
            type="text"
            value={tagsText}
            onChange={(e) => setTagsText(e.target.value)}
            placeholder="Tags (comma-separated, e.g. lifetimes, sqlx)"
            className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs outline-none sm:w-72 dark:border-slate-700 dark:bg-slate-900"
          />
          <div className="flex gap-2">
            {editingId ? (
              <button
                type="button"
                onClick={() => {
                  setEditingId(undefined);
                  setTitle('');
                  setBody('');
                }}
                className="rounded-lg border border-slate-200 px-3 py-1.5 text-xs font-medium dark:border-slate-700"
              >
                Cancel
              </button>
            ) : null}
            <button
              type="submit"
              className="rounded-lg bg-orange-600 px-4 py-1.5 text-xs font-semibold text-white hover:bg-orange-500"
            >
              {editingId ? 'Update Note' : 'Save Note'}
            </button>
          </div>
        </div>
      </form>

      <div className="flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-1.5 dark:border-slate-700 dark:bg-[#0f1523]">
        <Search className="h-4 w-4 text-orange-500" />
        <input
          type="text"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search personal notes..."
          className="w-full bg-transparent text-xs outline-none"
        />
      </div>

      <div className="space-y-3">
        {filteredNotes.length === 0 ? (
          <div className="rounded-xl border border-dashed border-slate-300 p-8 text-center text-xs text-slate-500 dark:border-slate-700">
            No notes matching your filter.
          </div>
        ) : (
          filteredNotes.map((n) => (
            <div
              key={n.id}
              className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]"
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <div className="flex items-center gap-2">
                    <Badge variant="accent">{n.targetType}</Badge>
                    <h3 className="text-sm font-semibold text-slate-900 dark:text-white">{n.title}</h3>
                  </div>
                  <p className="mt-2 whitespace-pre-wrap text-xs leading-relaxed text-slate-600 dark:text-slate-300">
                    {n.body}
                  </p>
                </div>
                <div className="flex gap-1.5">
                  <button
                    type="button"
                    onClick={() => startEdit(n)}
                    className="rounded p-1 text-slate-400 hover:text-orange-500"
                    aria-label="Edit note"
                  >
                    <Pencil className="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    onClick={() => deleteNote(n.id)}
                    className="rounded p-1 text-slate-400 hover:text-rose-500"
                    aria-label="Delete note"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
              <div className="mt-3 flex flex-wrap items-center justify-between text-[11px] text-slate-400">
                <div className="flex gap-1">
                  {n.tags.map((t) => (
                    <span key={t} className="rounded bg-slate-100 px-1.5 py-0.5 font-mono dark:bg-slate-800">
                      #{t}
                    </span>
                  ))}
                </div>
                <span>Updated {new Date(n.updatedAt).toLocaleString()}</span>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}

export function SettingsPage() {
  const { pkm, customBundle, updatePreferences, importCustomBundle, resetCustomBundle } = useVault();
  const [importStatus, setImportStatus] = useState<string | null>(null);

  const exportBundle = () => {
    downloadTextFile('rustvault-custom-content.json', JSON.stringify(customBundle, null, 2));
  };

  const handleImportFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      const check = validateCustomBundle(parsed);
      if (!check.valid || !check.bundle) {
        setImportStatus(`Import rejected: ${check.errors.join(' ')}`);
        return;
      }
      importCustomBundle(check.bundle);
      setImportStatus(
        `Imported ${check.bundle.topics.length} topics, ${check.bundle.syntax.length} syntax entries, ${check.bundle.snippets.length} snippets.`,
      );
    } catch (err) {
      setImportStatus(`Invalid JSON file: ${err instanceof Error ? err.message : String(err)}`);
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Settings & Portability</h1>
        <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
          Customize interface preferences and import/export local RustVault knowledge bundles.
        </p>
      </div>

      <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
        <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Appearance</h2>
        <div className="flex items-center justify-between text-xs">
          <span>Color Theme</span>
          <div className="flex gap-2">
            {(['dark', 'light'] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                onClick={() => updatePreferences({ theme: mode })}
                className={`rounded-lg border px-3 py-1.5 capitalize ${
                  pkm.preferences.theme === mode
                    ? 'border-orange-500 bg-orange-500/15 font-semibold text-orange-600 dark:text-orange-300'
                    : 'border-slate-200 dark:border-slate-700'
                }`}
              >
                {mode}
              </button>
            ))}
          </div>
        </div>

        <div className="flex items-center justify-between border-t border-slate-100 pt-3 text-xs dark:border-slate-800">
          <div>
            <div className="font-medium text-slate-800 dark:text-slate-200">Topic Audio Narration (Optional TTS)</div>
            <div className="text-[11px] text-slate-500 dark:text-slate-400">
              Show Qwen 0.6B / Browser Speech player on topic pages. Start Docker with <code className="font-mono">--profile tts</code> for local Qwen 0.6B neural voice.
            </div>
          </div>
          <div className="flex gap-2">
            {([
              { value: true, label: 'Enabled' },
              { value: false, label: 'Hidden' },
            ] as const).map((opt) => (
              <button
                key={opt.label}
                type="button"
                onClick={() => updatePreferences({ enableTts: opt.value })}
                className={`rounded-lg border px-3 py-1.5 ${
                  pkm.preferences.enableTts === opt.value
                    ? 'border-orange-500 bg-orange-500/15 font-semibold text-orange-600 dark:text-orange-300'
                    : 'border-slate-200 dark:border-slate-700'
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-3 border-t border-slate-100 pt-3 text-xs dark:border-slate-800">
          <div className="flex items-center justify-between gap-4">
            <div>
              <div className="font-medium text-slate-800 dark:text-slate-200">OpenCode AI Playground</div>
              <div className="text-[11px] text-slate-500 dark:text-slate-400">
                Show the AI Playground in the sidebar and connect to a local <code className="font-mono">opencode serve</code> instance.
              </div>
            </div>
            <div className="flex shrink-0 gap-2">
              {([
                { value: true, label: 'Enabled' },
                { value: false, label: 'Hidden' },
              ] as const).map((opt) => (
                <button
                  key={opt.label}
                  type="button"
                  onClick={() => updatePreferences({ enableOpencode: opt.value })}
                  className={`rounded-lg border px-3 py-1.5 ${
                    pkm.preferences.enableOpencode === opt.value
                      ? 'border-orange-500 bg-orange-500/15 font-semibold text-orange-600 dark:text-orange-300'
                      : 'border-slate-200 dark:border-slate-700'
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          <div className="grid gap-3 sm:grid-cols-2">
            <label className="space-y-1">
              <span className="block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                Default Connection Mode
              </span>
              <select
                value={pkm.preferences.opencodeConnectionMode}
                onChange={(e) =>
                  updatePreferences({
                    opencodeConnectionMode: e.target.value as 'auto' | 'proxy' | 'direct',
                  })
                }
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-900"
              >
                <option value="auto">Auto (Vite proxy in dev, Direct in build)</option>
                <option value="proxy">Same-Origin Proxy (/api/opencode)</option>
                <option value="direct">Direct Server URL</option>
              </select>
            </label>

            <label className="space-y-1">
              <span className="block text-[11px] font-medium text-slate-600 dark:text-slate-400">
                Direct OpenCode Server URL
              </span>
              <input
                type="url"
                value={pkm.preferences.opencodeBaseUrl}
                onChange={(e) => updatePreferences({ opencodeBaseUrl: e.target.value })}
                placeholder="http://localhost:4096"
                className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 font-mono text-xs outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
              />
            </label>
          </div>
        </div>
      </section>

      <section className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
        <h2 className="text-sm font-semibold text-slate-900 dark:text-white">Import / Export Custom Content</h2>
        <p className="text-xs text-slate-500">
          Local custom additions: {customBundle.categories.length} categories, {customBundle.topics.length} topics,{' '}
          {customBundle.syntax.length} syntax entries, {customBundle.comparisons.length} comparisons,{' '}
          {customBundle.errors.length} errors, {customBundle.snippets.length} snippets.
        </p>

        <div className="flex flex-wrap gap-3">
          <button
            type="button"
            onClick={exportBundle}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium hover:border-orange-500/50 dark:border-slate-700"
          >
            <Download className="h-3.5 w-3.5 text-orange-500" /> Export Custom Bundle
          </button>

          <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-2 text-xs font-medium hover:border-orange-500/50 dark:border-slate-700">
            <Upload className="h-3.5 w-3.5 text-sky-500" /> Import JSON Bundle
            <input type="file" accept=".json,application/json" onChange={handleImportFile} className="hidden" />
          </label>

          <button
            type="button"
            onClick={resetCustomBundle}
            className="inline-flex items-center gap-1.5 rounded-lg border border-rose-500/30 px-3 py-2 text-xs font-medium text-rose-500 hover:bg-rose-500/10"
          >
            <Trash2 className="h-3.5 w-3.5" /> Reset Local Additions
          </button>
        </div>

        {importStatus ? (
          <div className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs dark:border-slate-800 dark:bg-slate-900">
            {importStatus}
          </div>
        ) : null}
      </section>
    </div>
  );
}
