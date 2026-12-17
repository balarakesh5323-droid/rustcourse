import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import {
  ArrowLeft,
  ArrowRight,
  Bookmark,
  CheckCircle2,
  ExternalLink,
  FolderGit2,
  Plus,
  RotateCcw,
  StickyNote,
  Tag,
  X,
} from 'lucide-react';
import { MarkdownRenderer } from '@/components/markdown/MarkdownRenderer';
import { TopicNarrator } from '@/components/tts/TopicNarrator';
import { Badge, DifficultyBadge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';

export function TopicPage() {
  const { topicId } = useParams<{ topicId: string }>();
  const {
    content,
    pkm,
    toggleBookmark,
    setTopicStatus,
    addCustomTag,
    removeCustomTag,
    upsertNote,
    recordRecentView,
  } = useVault();

  const [newTag, setNewTag] = useState('');
  const [showNoteEditor, setShowNoteEditor] = useState(false);
  const [noteTitle, setNoteTitle] = useState('');
  const [noteBody, setNoteBody] = useState('');

  const topicIndex = content.topics.findIndex((t) => t.id === topicId);
  const topic = topicIndex >= 0 ? content.topics[topicIndex] : undefined;

  useEffect(() => {
    if (topic) {
      recordRecentView({
        kind: 'topic',
        id: topic.id,
        title: topic.title,
        url: `/topics/${topic.id}`,
      });
    }
  }, [topic, recordRecentView]);

  if (!topic) {
    return (
      <div className="mx-auto max-w-3xl rounded-xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-[#0f1523]">
        <h1 className="text-xl font-bold text-slate-900 dark:text-white">Topic not found</h1>
        <p className="mt-2 text-sm text-slate-500">No topic matches "{topicId}".</p>
        <Link to="/topics" className="mt-4 inline-block text-sm font-medium text-orange-500 hover:underline">
          ← Browse all topics
        </Link>
      </div>
    );
  }

  const category = content.categories.find((c) => c.id === topic.category);
  const isBookmarked = pkm.bookmarks.includes(topic.id);
  const status = pkm.topicStatuses[topic.id] ?? 'none';
  const customTags = pkm.customTagsByTopic[topic.id] ?? [];
  const topicNotes = pkm.notes.filter((n) => n.targetType === 'topic' && n.targetId === topic.id);

  const prevTopic = topicIndex > 0 ? content.topics[topicIndex - 1] : undefined;
  const nextTopic = topicIndex < content.topics.length - 1 ? content.topics[topicIndex + 1] : undefined;

  const handleAddNote = (e: React.FormEvent) => {
    e.preventDefault();
    if (!noteBody.trim()) return;
    upsertNote({
      targetType: 'topic',
      targetId: topic.id,
      title: noteTitle.trim() || `${topic.title} note`,
      body: noteBody.trim(),
      tags: topic.tags.slice(0, 3),
    });
    setNoteTitle('');
    setNoteBody('');
    setShowNoteEditor(false);
  };

  return (
    <div className="mx-auto flex max-w-7xl gap-8">
      {/* Main article column */}
      <article className="min-w-0 flex-1 space-y-6">
        <header className="space-y-4 rounded-2xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-center gap-2">
              {category ? (
                <Link to={`/category/${category.id}`}>
                  <Badge variant="accent">{category.title}</Badge>
                </Link>
              ) : null}
              <DifficultyBadge difficulty={topic.difficulty} />
              <span className="text-xs text-slate-400">Updated {topic.lastUpdated}</span>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={() => setTopicStatus(topic.id, status === 'understood' ? 'none' : 'understood')}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition ${
                  status === 'understood'
                    ? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-700 dark:text-emerald-300'
                    : 'border-slate-200 text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800'
                }`}
              >
                <CheckCircle2 className="h-3.5 w-3.5" />
                Understood
              </button>

              <button
                type="button"
                onClick={() => setTopicStatus(topic.id, status === 'revision' ? 'none' : 'revision')}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition ${
                  status === 'revision'
                    ? 'border-amber-500/40 bg-amber-500/15 text-amber-700 dark:text-amber-300'
                    : 'border-slate-200 text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800'
                }`}
              >
                <RotateCcw className="h-3.5 w-3.5" />
                Revision
              </button>

              <button
                type="button"
                onClick={() => toggleBookmark(topic.id)}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition ${
                  isBookmarked
                    ? 'border-orange-500/40 bg-orange-500/15 text-orange-600 dark:text-orange-300'
                    : 'border-slate-200 text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800'
                }`}
              >
                <Bookmark className={`h-3.5 w-3.5 ${isBookmarked ? 'fill-current' : ''}`} />
                {isBookmarked ? 'Bookmarked' : 'Bookmark'}
              </button>

              <button
                type="button"
                onClick={() => setShowNoteEditor((v) => !v)}
                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-2.5 py-1 text-xs font-medium text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
              >
                <StickyNote className="h-3.5 w-3.5" />
                Add Note ({topicNotes.length})
              </button>
            </div>
          </div>

          <div>
            <h1 className="text-2xl font-bold tracking-tight text-slate-900 sm:text-3xl dark:text-white">
              {topic.title}
            </h1>
            <p className="mt-2 text-sm leading-relaxed text-slate-600 dark:text-slate-300">
              <InlineText text={topic.shortDescription} />
            </p>
          </div>

          {/* Metadata grid: aliases, prerequisites, source projects, tags */}
          <div className="grid gap-3 border-t border-slate-100 pt-4 text-xs sm:grid-cols-2 dark:border-slate-800">
            <div>
              <span className="font-semibold text-slate-500">Source Projects: </span>
              {topic.projects.length === 0 ? (
                <span className="text-slate-400">General reference</span>
              ) : (
                <span className="inline-flex flex-wrap gap-1.5">
                  {topic.projects.map((pid) => (
                    <Link
                      key={pid}
                      to={`/projects/${pid}`}
                      className="inline-flex items-center gap-1 rounded bg-slate-100 px-2 py-0.5 font-mono text-orange-600 hover:underline dark:bg-slate-800 dark:text-orange-300"
                    >
                      <FolderGit2 className="h-3 w-3" /> {pid}
                    </Link>
                  ))}
                </span>
              )}
            </div>

            <div>
              <span className="font-semibold text-slate-500">Prerequisites: </span>
              {topic.prerequisites.length === 0 ? (
                <span className="text-slate-400">None</span>
              ) : (
                <span className="inline-flex flex-wrap gap-1.5">
                  {topic.prerequisites.map((pre) => {
                    const pt = content.topics.find((x) => x.id === pre);
                    return (
                      <Link key={pre} to={`/topics/${pre}`} className="text-sky-600 hover:underline dark:text-sky-400">
                        {pt?.title ?? pre}
                      </Link>
                    );
                  })}
                </span>
              )}
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            {topic.tags.map((tag) => (
              <span
                key={tag}
                className="rounded bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600 dark:bg-slate-800 dark:text-slate-300"
              >
                #{tag}
              </span>
            ))}
            {customTags.map((tag) => (
              <span
                key={tag}
                className="inline-flex items-center gap-1 rounded border border-orange-500/30 bg-orange-500/10 px-2 py-0.5 font-mono text-[11px] text-orange-700 dark:text-orange-300"
              >
                <Tag className="h-2.5 w-2.5" />
                {tag}
                <button type="button" onClick={() => removeCustomTag(topic.id, tag)} aria-label="Remove custom tag">
                  <X className="h-3 w-3" />
                </button>
              </span>
            ))}
            <form
              onSubmit={(e) => {
                e.preventDefault();
                addCustomTag(topic.id, newTag);
                setNewTag('');
              }}
              className="inline-flex items-center gap-1"
            >
              <input
                type="text"
                value={newTag}
                onChange={(e) => setNewTag(e.target.value)}
                placeholder="+ tag"
                className="w-20 rounded border border-slate-200 bg-transparent px-1.5 py-0.5 text-[11px] outline-none focus:border-orange-500 dark:border-slate-700"
              />
              <button type="submit" className="text-slate-400 hover:text-orange-500" aria-label="Add tag">
                <Plus className="h-3.5 w-3.5" />
              </button>
            </form>
          </div>
        </header>

        {/* Inline Personal Note Drawer */}
        {showNoteEditor || topicNotes.length > 0 ? (
          <section className="space-y-3 rounded-xl border border-amber-500/30 bg-amber-500/5 p-4">
            <div className="flex items-center justify-between">
              <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
                <StickyNote className="h-4 w-4 text-amber-500" />
                Personal Notes for This Topic
              </h2>
              <button
                type="button"
                onClick={() => setShowNoteEditor((v) => !v)}
                className="text-xs font-medium text-orange-500 hover:underline"
              >
                {showNoteEditor ? 'Close editor' : '+ New note'}
              </button>
            </div>

            {showNoteEditor ? (
              <form onSubmit={handleAddNote} className="space-y-2.5">
                <input
                  type="text"
                  value={noteTitle}
                  onChange={(e) => setNoteTitle(e.target.value)}
                  placeholder="Note title (optional)"
                  className="w-full rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
                />
                <textarea
                  rows={3}
                  value={noteBody}
                  onChange={(e) => setNoteBody(e.target.value)}
                  placeholder="Write your mental model, reminder, or gotcha..."
                  className="w-full rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-900"
                />
                <button
                  type="submit"
                  className="rounded-lg bg-orange-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-orange-500"
                >
                  Save Note
                </button>
              </form>
            ) : null}

            {topicNotes.map((n) => (
              <div key={n.id} className="rounded-lg border border-slate-200 bg-white p-3 text-xs dark:border-slate-800 dark:bg-[#0f1523]">
                <div className="font-semibold text-slate-900 dark:text-white">{n.title}</div>
                <p className="mt-1 whitespace-pre-wrap text-slate-600 dark:text-slate-300">{n.body}</p>
              </div>
            ))}
          </section>
        ) : null}

        {/* Optional Qwen 0.6B / Browser TTS Topic Explainer */}
        {pkm.preferences.enableTts ? <TopicNarrator topic={topic} /> : null}

        {/* Article Markdown Content */}
        <section className="rounded-2xl border border-slate-200 bg-white p-6 sm:p-8 dark:border-slate-800 dark:bg-[#0f1523]">
          <MarkdownRenderer markdown={topic.body} />
        </section>

        {/* Related Topics & Official Docs Cards */}
        <div className="grid gap-4 md:grid-cols-2">
          <section className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
            <h2 className="mb-2.5 text-sm font-semibold text-slate-900 dark:text-white">Related Topics</h2>
            <div className="space-y-1.5">
              {topic.related.map((relId) => {
                const rel = content.topics.find((t) => t.id === relId);
                return (
                  <Link
                    key={relId}
                    to={`/topics/${relId}`}
                    className="flex items-center justify-between rounded-lg px-2.5 py-2 text-xs hover:bg-slate-100 dark:hover:bg-slate-800"
                  >
                    <span className="font-medium text-slate-700 dark:text-slate-200">{rel?.title ?? relId}</span>
                    <ArrowRight className="h-3.5 w-3.5 text-slate-400" />
                  </Link>
                );
              })}
            </div>
          </section>

          <section className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
            <h2 className="mb-2.5 text-sm font-semibold text-slate-900 dark:text-white">Official References</h2>
            <div className="space-y-1.5">
              {topic.officialDocs.map((doc) => (
                <a
                  key={doc.url}
                  href={doc.url}
                  target="_blank"
                  rel="noreferrer"
                  className="flex items-center justify-between rounded-lg px-2.5 py-2 text-xs text-sky-600 hover:bg-slate-100 dark:text-sky-400 dark:hover:bg-slate-800"
                >
                  <span className="truncate font-medium">{doc.title}</span>
                  <ExternalLink className="h-3.5 w-3.5 shrink-0" />
                </a>
              ))}
            </div>
          </section>
        </div>

        {/* Prev / Next Navigation */}
        <nav className="flex items-center justify-between gap-4 border-t border-slate-200 pt-4 dark:border-slate-800">
          {prevTopic ? (
            <Link
              to={`/topics/${prevTopic.id}`}
              className="flex items-center gap-2 rounded-xl border border-slate-200 bg-white px-4 py-3 text-xs hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
            >
              <ArrowLeft className="h-4 w-4 text-slate-400" />
              <div>
                <div className="text-[10px] uppercase text-slate-400">Previous</div>
                <div className="font-semibold text-slate-800 dark:text-slate-100">{prevTopic.title}</div>
              </div>
            </Link>
          ) : (
            <div />
          )}

          {nextTopic ? (
            <Link
              to={`/topics/${nextTopic.id}`}
              className="flex items-center gap-2 rounded-xl border border-slate-200 bg-white px-4 py-3 text-right text-xs hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
            >
              <div>
                <div className="text-[10px] uppercase text-slate-400">Next</div>
                <div className="font-semibold text-slate-800 dark:text-slate-100">{nextTopic.title}</div>
              </div>
              <ArrowRight className="h-4 w-4 text-slate-400" />
            </Link>
          ) : null}
        </nav>
      </article>

      {/* Right Table of Contents */}
      <aside className="hidden w-60 shrink-0 xl:block">
        <div className="sticky top-20 rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="mb-2.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
            On This Page
          </div>
          <ul className="space-y-1 text-xs">
            {topic.headings
              .filter((h) => h.level === 2)
              .map((h) => (
                <li key={h.id}>
                  <a
                    href={`#${h.id}`}
                    className="block truncate rounded px-2 py-1 text-slate-600 hover:bg-slate-100 hover:text-orange-600 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-orange-300"
                  >
                    {h.text}
                  </a>
                </li>
              ))}
          </ul>
        </div>
      </aside>
    </div>
  );
}
