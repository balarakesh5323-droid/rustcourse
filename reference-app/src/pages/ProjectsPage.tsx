import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import {
  AlertTriangle,
  ArrowLeft,
  Box,
  ChevronRight,
  ExternalLink,
  FileCode2,
  FolderGit2,
  Terminal,
} from 'lucide-react';
import { CodeBlock } from '@/components/code/CodeBlock';
import { Badge } from '@/components/ui/Badge';
import { InlineText } from '@/components/ui/InlineText';
import { useVault } from '@/context/VaultContext';
import type { ProjectFileInfo } from '@/types/content';

export function ProjectsPage() {
  const { projectId } = useParams<{ projectId?: string }>();
  const { content, recordRecentView } = useVault();
  const [selectedFile, setSelectedFile] = useState<string>('src/main.rs');
  const [depFilter, setDepFilter] = useState<string>('all');

  const activeProject = projectId ? content.projects.find((p) => p.id === projectId) : undefined;

  useEffect(() => {
    if (activeProject) {
      const defaultFile =
        activeProject.files.find((f) => f.relativePath === 'src/lib.rs')?.relativePath ??
        activeProject.files.find((f) => f.kind === 'rust')?.relativePath ??
        activeProject.files[0]?.relativePath ??
        '';
      setSelectedFile(defaultFile);
      recordRecentView({
        kind: 'project',
        id: activeProject.id,
        title: `Lesson ${String(activeProject.lessonNumber).padStart(2, '0')}: ${activeProject.title}`,
        url: `/projects/${activeProject.id}`,
      });
    }
  }, [activeProject, recordRecentView]);

  if (projectId && !activeProject) {
    return (
      <div className="mx-auto max-w-3xl rounded-xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-[#0f1523]">
        <h1 className="text-xl font-bold text-slate-900 dark:text-white">Project not found</h1>
        <Link to="/projects" className="mt-3 inline-block text-sm text-orange-500 hover:underline">
          ← Back to Project Explorer
        </Link>
      </div>
    );
  }

  if (activeProject) {
    const guide = activeProject.guide;
    const currentFileInfo: ProjectFileInfo | undefined =
      activeProject.files.find((f) => f.relativePath === selectedFile) ?? activeProject.files[0];
    const fileGuide = currentFileInfo ? guide?.fileGuides[currentFileInfo.relativePath] : undefined;
    const fileUri = currentFileInfo
      ? `file:///${activeProject.absoluteDirectory}/${currentFileInfo.relativePath}`
      : `file:///${activeProject.absoluteDirectory}`;

    return (
      <div className="mx-auto max-w-6xl space-y-6">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <Link
            to="/projects"
            className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-500 hover:text-orange-500"
          >
            <ArrowLeft className="h-3.5 w-3.5" /> All {content.projects.length} Projects
          </Link>
          <a
            href={`file:///${activeProject.absoluteDirectory}`}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-1 text-xs font-mono text-slate-600 hover:border-orange-500/50 dark:border-slate-700 dark:text-slate-300"
          >
            <FolderGit2 className="h-3.5 w-3.5 text-orange-500" />
            {activeProject.directory}
            <ExternalLink className="h-3 w-3" />
          </a>
        </div>

        {/* Project Header */}
        <section className="rounded-2xl border border-slate-200 bg-white p-6 dark:border-slate-800 dark:bg-[#0f1523]">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="accent">Lesson {String(activeProject.lessonNumber).padStart(2, '0')}</Badge>
            <Badge>Edition {activeProject.edition}</Badge>
            <Badge>{activeProject.totalLines} lines</Badge>
            <span className="font-mono text-xs text-slate-400">pkg: {activeProject.packageName}</span>
          </div>

          <h1 className="mt-2 text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
            {activeProject.title}
          </h1>
          <p className="mt-2 text-sm leading-relaxed text-slate-600 dark:text-slate-300">
            <InlineText text={guide?.description ?? activeProject.readmeSummary} />
          </p>

          {/* Concepts & Run Commands */}
          <div className="mt-5 grid gap-4 border-t border-slate-100 pt-4 md:grid-cols-2 dark:border-slate-800">
            <div>
              <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                Concepts Demonstrated
              </div>
              <div className="flex flex-wrap gap-1.5">
                {(guide?.concepts ?? []).map((c) => (
                  <Link
                    key={c.topicId}
                    to={`/topics/${c.topicId}`}
                    className="inline-flex items-center gap-1 rounded-md border border-orange-500/30 bg-orange-500/10 px-2.5 py-1 text-xs font-medium text-orange-700 hover:bg-orange-500/20 dark:text-orange-300"
                  >
                    {c.label} <ChevronRight className="h-3 w-3" />
                  </Link>
                ))}
              </div>
            </div>

            <div>
              <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                Commands to Run
              </div>
              <div className="space-y-1.5">
                {(guide?.commands ?? [`cargo run -p ${activeProject.packageName}`]).map((cmd) => (
                  <div
                    key={cmd}
                    className="flex items-center gap-2 rounded-md border border-slate-200 bg-slate-50 px-3 py-1.5 font-mono text-xs text-slate-800 dark:border-slate-800 dark:bg-[#090d16] dark:text-slate-200"
                  >
                    <Terminal className="h-3.5 w-3.5 shrink-0 text-orange-500" />
                    <span>{cmd}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {guide?.notes?.length ? (
            <div className="mt-4 rounded-lg border border-amber-500/30 bg-amber-500/5 p-3 text-xs text-amber-800 dark:text-amber-200">
              <div className="mb-1 flex items-center gap-1.5 font-semibold">
                <AlertTriangle className="h-3.5 w-3.5 text-amber-500" /> Audit Notes & Observations
              </div>
              <ul className="list-disc space-y-1 pl-4">
                {guide.notes.map((n) => (
                  <li key={n}><InlineText text={n} /></li>
                ))}
              </ul>
            </div>
          ) : null}
        </section>

        {/* Dependencies & File Tree Browser */}
        <div className="grid gap-6 lg:grid-cols-12">
          <aside className="space-y-4 lg:col-span-4">
            {/* File Tree */}
            <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
              <h2 className="mb-2.5 text-xs font-semibold uppercase tracking-wider text-slate-400">
                Project File Tree ({activeProject.files.length})
              </h2>
              <div className="space-y-1">
                {activeProject.files.map((f) => {
                  const active = f.relativePath === currentFileInfo?.relativePath;
                  return (
                    <button
                      key={f.relativePath}
                      type="button"
                      onClick={() => setSelectedFile(f.relativePath)}
                      className={`flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left font-mono text-xs transition ${
                        active
                          ? 'bg-orange-500/15 font-semibold text-orange-700 dark:text-orange-300'
                          : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800/70'
                      }`}
                    >
                      <span className="flex min-w-0 items-center gap-2">
                        <FileCode2 className="h-3.5 w-3.5 shrink-0 text-orange-500" />
                        <span className="truncate">{f.relativePath}</span>
                      </span>
                      <span className="ml-2 shrink-0 text-[10px] text-slate-400">{f.lines}L</span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Cargo.toml Dependencies */}
            <div className="rounded-xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-[#0f1523]">
              <h2 className="mb-2.5 flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider text-slate-400">
                <Box className="h-3.5 w-3.5 text-orange-500" />
                Cargo.toml Dependencies ({activeProject.dependencies.length})
              </h2>
              {activeProject.dependencies.length === 0 ? (
                <p className="text-xs text-slate-500">Zero external crates (pure Rust standard library).</p>
              ) : (
                <div className="space-y-2">
                  {activeProject.dependencies.map((dep) => (
                    <div
                      key={dep.name}
                      className="rounded-lg border border-slate-100 bg-slate-50 p-2.5 text-xs dark:border-slate-800 dark:bg-slate-900/60"
                    >
                      <div className="flex items-center justify-between font-mono font-semibold text-slate-900 dark:text-white">
                        <span>{dep.name}</span>
                        <span className="text-orange-500">{dep.req}</span>
                      </div>
                      {dep.features.length > 0 ? (
                        <div className="mt-1 flex flex-wrap gap-1">
                          {dep.features.map((feat) => (
                            <span
                              key={feat}
                              className="rounded bg-slate-200/80 px-1.5 py-0.5 font-mono text-[10px] text-slate-600 dark:bg-slate-800 dark:text-slate-300"
                            >
                              {feat}
                            </span>
                          ))}
                        </div>
                      ) : null}
                    </div>
                  ))}
                </div>
              )}
            </div>
          </aside>

          {/* Selected File Details & Line-Referenced Excerpts */}
          <section className="space-y-4 lg:col-span-8">
            {currentFileInfo ? (
              <div className="rounded-xl border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-[#0f1523]">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3 dark:border-slate-800">
                  <div>
                    <div className="font-mono text-sm font-semibold text-slate-900 dark:text-white">
                      {currentFileInfo.repoPath}
                    </div>
                    <div className="mt-0.5 text-xs text-slate-500">
                      {currentFileInfo.lines} lines • {currentFileInfo.bytes} bytes • kind: {currentFileInfo.kind}
                    </div>
                  </div>
                  <a
                    href={fileUri}
                    className="inline-flex items-center gap-1 rounded-lg border border-slate-200 px-2.5 py-1 text-xs font-medium text-sky-600 hover:border-sky-500/40 dark:border-slate-700 dark:text-sky-400"
                  >
                    Open Source File <ExternalLink className="h-3 w-3" />
                  </a>
                </div>

                {fileGuide ? (
                  <div className="mt-4 space-y-4">
                    <div>
                      <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                        File Responsibility
                      </h3>
                      <p className="mt-1 text-sm text-slate-700 dark:text-slate-300">
                        <InlineText text={fileGuide.responsibility} />
                      </p>
                    </div>

                    {fileGuide.symbols.length > 0 ? (
                      <div>
                        <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                          Important Types & Functions
                        </h3>
                        <ul className="mt-1.5 grid gap-1.5 sm:grid-cols-2">
                          {fileGuide.symbols.map((sym) => (
                            <li
                              key={sym}
                              className="rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 font-mono text-xs text-slate-700 dark:border-slate-800 dark:bg-slate-900/60 dark:text-slate-200"
                            >
                              {sym}
                            </li>
                          ))}
                        </ul>
                      </div>
                    ) : null}

                    {fileGuide.concepts.length > 0 ? (
                      <div>
                        <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                          Linked Reference Concepts
                        </h3>
                        <div className="mt-1.5 flex flex-wrap gap-1.5">
                          {fileGuide.concepts.map((tid) => {
                            const topic = content.topics.find((t) => t.id === tid);
                            return (
                              <Link
                                key={tid}
                                to={`/topics/${tid}`}
                                className="rounded-md bg-orange-500/10 px-2.5 py-1 text-xs font-medium text-orange-600 hover:underline dark:text-orange-300"
                              >
                                {topic?.title ?? tid}
                              </Link>
                            );
                          })}
                        </div>
                      </div>
                    ) : null}

                    {fileGuide.excerpts.length > 0 ? (
                      <div>
                        <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                          Verified Repository Excerpts
                        </h3>
                        {fileGuide.excerpts.map((ex) => (
                          <CodeBlock
                            key={ex.label}
                            code={ex.code}
                            language={currentFileInfo.kind === 'migration' ? 'sql' : 'rust'}
                            label={`${ex.label} (${currentFileInfo.relativePath} ${ex.lines})`}
                          />
                        ))}
                      </div>
                    ) : null}
                  </div>
                ) : (
                  <p className="mt-4 text-xs text-slate-500">
                    {currentFileInfo.kind === 'manifest'
                      ? 'Cargo package manifest defining crate metadata and dependencies (listed in the left panel).'
                      : currentFileInfo.kind === 'readme'
                        ? 'Lesson README guide and exercises in the repository.'
                        : 'Open the source file directly via the link above to inspect its full contents.'}
                  </p>
                )}
              </div>
            ) : null}
          </section>
        </div>
      </div>
    );
  }

  // Catalog view
  const allDeps = Array.from(
    new Set(content.projects.flatMap((p) => p.dependencies.map((d) => d.name))),
  ).sort();

  const visibleProjects =
    depFilter === 'all'
      ? content.projects
      : depFilter === 'std-only'
        ? content.projects.filter((p) => p.dependencies.length === 0)
        : content.projects.filter((p) => p.dependencies.some((d) => d.name === depFilter));

  return (
    <div className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-col justify-between gap-4 border-b border-slate-200 pb-4 sm:flex-row sm:items-end dark:border-slate-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">Project Explorer</h1>
          <p className="mt-1 text-sm text-slate-600 dark:text-slate-400">
            All {content.projects.length} Cargo workspace lessons indexed from <code>Cargo.toml</code> and{' '}
            <code>cargo metadata</code>.
          </p>
        </div>

        <select
          value={depFilter}
          onChange={(e) => setDepFilter(e.target.value)}
          aria-label="Filter projects by dependency"
          className="rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 dark:border-slate-700 dark:bg-[#0f1523] dark:text-slate-200"
        >
          <option value="all">All Dependencies ({content.projects.length})</option>
          <option value="std-only">std-only (No External Crates)</option>
          {allDeps.map((d) => (
            <option key={d} value={d}>
              Uses {d}
            </option>
          ))}
        </select>
      </div>

      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {visibleProjects.map((proj) => (
          <Link
            key={proj.id}
            to={`/projects/${proj.id}`}
            className="group flex flex-col justify-between rounded-xl border border-slate-200 bg-white p-4 transition hover:border-orange-500/50 dark:border-slate-800 dark:bg-[#0f1523]"
          >
            <div>
              <div className="flex items-center justify-between">
                <Badge variant="accent">Lesson {String(proj.lessonNumber).padStart(2, '0')}</Badge>
                <span className="font-mono text-[11px] text-slate-400">
                  {proj.files.length} files • {proj.totalLines}L
                </span>
              </div>

              <h2 className="mt-2.5 text-base font-semibold text-slate-900 group-hover:text-orange-600 dark:text-white dark:group-hover:text-orange-300">
                {proj.title}
              </h2>
              <p className="mt-1 line-clamp-2 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                <InlineText text={proj.guide?.description ?? proj.readmeSummary} />
              </p>
            </div>

            <div className="mt-3 flex flex-wrap gap-1 border-t border-slate-100 pt-3 dark:border-slate-800">
              {proj.dependencies.length === 0 ? (
                <span className="rounded bg-emerald-500/10 px-1.5 py-0.5 font-mono text-[10px] text-emerald-700 dark:text-emerald-300">
                  std-only
                </span>
              ) : (
                proj.dependencies.slice(0, 5).map((d) => (
                  <span
                    key={d.name}
                    className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-[10px] text-slate-600 dark:bg-slate-800 dark:text-slate-300"
                  >
                    {d.name}
                  </span>
                ))
              )}
            </div>
          </Link>
        ))}
      </div>
    </div>
  );
}
