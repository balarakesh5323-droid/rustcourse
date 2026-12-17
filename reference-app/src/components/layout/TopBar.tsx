import { useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import {
  ChevronRight,
  Clock,
  Compass,
  Keyboard,
  Menu,
  Moon,
  Search,
  Sun,
  X,
} from 'lucide-react';
import { useVault } from '@/context/VaultContext';

interface TopBarProps {
  onOpenMobileMenu: () => void;
}

export function TopBar({ onOpenMobileMenu }: TopBarProps) {
  const { pkm, content, setCommandOpen, updatePreferences } = useVault();
  const location = useLocation();
  const navigate = useNavigate();
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [showRecentMenu, setShowRecentMenu] = useState(false);
  const [showQuickNav, setShowQuickNav] = useState(false);

  const breadcrumbs = buildBreadcrumbs(location.pathname, content);
  const isDark = pkm.preferences.theme === 'dark';

  return (
    <>
      <header className="sticky top-0 z-30 border-b border-slate-200 bg-white/90 backdrop-blur-md dark:border-slate-800 dark:bg-[#090d16]/90">
        <div className="flex h-14 items-center justify-between gap-3 px-4 lg:px-6">
          <div className="flex min-w-0 items-center gap-2.5">
            <button
              type="button"
              onClick={onOpenMobileMenu}
              className="rounded-md p-1.5 text-slate-600 hover:bg-slate-100 lg:hidden dark:text-slate-300 dark:hover:bg-slate-800"
              aria-label="Open navigation menu"
            >
              <Menu className="h-5 w-5" />
            </button>

            <nav aria-label="Breadcrumb" className="hidden min-w-0 items-center gap-1 text-xs sm:flex">
              <Link to="/" className="font-medium text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white">
                RustVault
              </Link>
              {breadcrumbs.map((bc, idx) => (
                <span key={bc.path} className="flex min-w-0 items-center gap-1">
                  <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-400" />
                  {idx === breadcrumbs.length - 1 ? (
                    <span className="truncate font-semibold text-slate-900 dark:text-slate-100">{bc.label}</span>
                  ) : (
                    <Link
                      to={bc.path}
                      className="truncate text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                    >
                      {bc.label}
                    </Link>
                  )}
                </span>
              ))}
            </nav>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setCommandOpen(true)}
              className="flex items-center gap-2.5 rounded-lg border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs text-slate-500 transition hover:border-orange-500/50 hover:text-slate-900 dark:border-slate-700/80 dark:bg-slate-900 dark:text-slate-400 dark:hover:border-orange-500/50 dark:hover:text-slate-100"
            >
              <Search className="h-3.5 w-3.5 text-orange-500" />
              <span className="hidden sm:inline">Search Rust concepts, code, errors...</span>
              <span className="sm:hidden">Search...</span>
              <kbd className="rounded border border-slate-300 bg-white px-1.5 py-0.5 font-mono text-[10px] text-slate-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-400">
                Ctrl+K
              </kbd>
            </button>

            <div className="relative">
              <button
                type="button"
                onClick={() => {
                  setShowQuickNav((s) => !s);
                  setShowRecentMenu(false);
                }}
                className="inline-flex items-center gap-1 rounded-md border border-slate-200 px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100 dark:border-slate-800 dark:text-slate-300 dark:hover:bg-slate-800"
                title="Quick Navigation"
              >
                <Compass className="h-3.5 w-3.5 text-orange-500" />
                <span className="hidden md:inline">Jump</span>
              </button>
              {showQuickNav ? (
                <div className="absolute right-0 mt-2 w-56 rounded-lg border border-slate-200 bg-white p-1.5 shadow-xl dark:border-slate-800 dark:bg-[#0f1523]">
                  <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-slate-400">
                    Quick Navigation
                  </div>
                  {[
                    { label: 'Syntax Reference', to: '/syntax' },
                    { label: 'Project Explorer (25)', to: '/projects' },
                    { label: 'Comparisons (22)', to: '/comparisons' },
                    { label: 'Error Cookbook (14)', to: '/errors' },
                    { label: 'Code Snippets (21)', to: '/snippets' },
                    { label: 'Content Studio', to: '/studio' },
                  ].map((item) => (
                    <button
                      key={item.to}
                      type="button"
                      onClick={() => {
                        setShowQuickNav(false);
                        navigate(item.to);
                      }}
                      className="flex w-full items-center rounded-md px-2.5 py-1.5 text-left text-xs text-slate-700 hover:bg-slate-100 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                      {item.label}
                    </button>
                  ))}
                </div>
              ) : null}
            </div>

            <div className="relative">
              <button
                type="button"
                onClick={() => {
                  setShowRecentMenu((s) => !s);
                  setShowQuickNav(false);
                }}
                className="inline-flex items-center gap-1 rounded-md border border-slate-200 px-2.5 py-1.5 text-xs font-medium text-slate-600 hover:bg-slate-100 dark:border-slate-800 dark:text-slate-300 dark:hover:bg-slate-800"
                title="Recently Viewed"
              >
                <Clock className="h-3.5 w-3.5" />
                <span className="hidden xl:inline">Recent</span>
              </button>
              {showRecentMenu ? (
                <div className="absolute right-0 mt-2 w-72 rounded-lg border border-slate-200 bg-white p-2 shadow-xl dark:border-slate-800 dark:bg-[#0f1523]">
                  <div className="mb-1 flex items-center justify-between px-2 py-1">
                    <span className="text-[10px] font-semibold uppercase tracking-wider text-slate-400">
                      Recently Viewed
                    </span>
                    <Link
                      to="/recent"
                      onClick={() => setShowRecentMenu(false)}
                      className="text-[11px] text-orange-500 hover:underline"
                    >
                      View all
                    </Link>
                  </div>
                  {pkm.recentlyViewed.length === 0 ? (
                    <div className="px-2 py-3 text-xs text-slate-500">No items viewed yet.</div>
                  ) : (
                    pkm.recentlyViewed.slice(0, 6).map((item) => (
                      <button
                        key={`${item.kind}-${item.id}`}
                        type="button"
                        onClick={() => {
                          setShowRecentMenu(false);
                          navigate(item.url);
                        }}
                        className="flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-xs text-slate-700 hover:bg-slate-100 dark:text-slate-200 dark:hover:bg-slate-800"
                      >
                        <span className="truncate">{item.title}</span>
                        <span className="ml-2 shrink-0 rounded bg-slate-100 px-1.5 py-0.5 text-[10px] uppercase text-slate-500 dark:bg-slate-800">
                          {item.kind}
                        </span>
                      </button>
                    ))
                  )}
                </div>
              ) : null}
            </div>

            <button
              type="button"
              onClick={() => setShowShortcuts(true)}
              className="rounded-md border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100 dark:border-slate-800 dark:text-slate-300 dark:hover:bg-slate-800"
              aria-label="Keyboard shortcuts"
              title="Keyboard Shortcuts"
            >
              <Keyboard className="h-4 w-4" />
            </button>

            <button
              type="button"
              onClick={() => updatePreferences({ theme: isDark ? 'light' : 'dark' })}
              className="rounded-md border border-slate-200 p-1.5 text-slate-600 hover:bg-slate-100 dark:border-slate-800 dark:text-slate-300 dark:hover:bg-slate-800"
              aria-label="Toggle theme"
              title={isDark ? 'Switch to light theme' : 'Switch to dark theme'}
            >
              {isDark ? <Sun className="h-4 w-4 text-amber-400" /> : <Moon className="h-4 w-4 text-slate-700" />}
            </button>
          </div>
        </div>
      </header>

      {showShortcuts ? (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs">
          <div className="w-full max-w-md rounded-xl border border-slate-200 bg-white p-5 shadow-2xl dark:border-slate-800 dark:bg-[#0f1523]">
            <div className="mb-4 flex items-center justify-between">
              <h2 className="text-base font-semibold text-slate-900 dark:text-white">Keyboard Shortcuts</h2>
              <button
                type="button"
                onClick={() => setShowShortcuts(false)}
                className="rounded p-1 text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="space-y-2.5 text-sm">
              {[
                { keys: 'Ctrl + K / Cmd + K', desc: 'Open command-palette global search' },
                { keys: '↑ / ↓', desc: 'Navigate search results in command palette' },
                { keys: 'Enter', desc: 'Open selected result or run full search' },
                { keys: 'Esc', desc: 'Close modal or command palette' },
              ].map((s) => (
                <div key={s.keys} className="flex items-center justify-between rounded-md bg-slate-50 px-3 py-2 dark:bg-slate-900/60">
                  <span className="text-slate-600 dark:text-slate-300">{s.desc}</span>
                  <kbd className="rounded border border-slate-300 bg-white px-2 py-0.5 font-mono text-xs text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                    {s.keys}
                  </kbd>
                </div>
              ))}
            </div>
          </div>
        </div>
      ) : null}
    </>
  );
}

function buildBreadcrumbs(
  pathname: string,
  content: ReturnType<typeof useVault>['content'],
): { label: string; path: string }[] {
  if (pathname === '/') return [{ label: 'Dashboard', path: '/' }];
  const parts = pathname.split('/').filter(Boolean);
  const crumbs: { label: string; path: string }[] = [];

  if (parts[0] === 'topics') {
    crumbs.push({ label: 'Topics', path: '/topics' });
    if (parts[1]) {
      const topic = content.topics.find((t) => t.id === parts[1]);
      crumbs.push({ label: topic?.title ?? parts[1], path: `/topics/${parts[1]}` });
    }
  } else if (parts[0] === 'category' && parts[1]) {
    const cat = content.categories.find((c) => c.id === parts[1]);
    crumbs.push({ label: cat?.title ?? parts[1], path: pathname });
  } else if (parts[0] === 'projects') {
    crumbs.push({ label: 'Projects', path: '/projects' });
    if (parts[1]) {
      const proj = content.projects.find((p) => p.id === parts[1]);
      crumbs.push({ label: proj ? `Lesson ${String(proj.lessonNumber).padStart(2, '0')}` : parts[1], path: pathname });
    }
  } else if (parts[0] === 'comparisons') {
    crumbs.push({ label: 'Comparisons', path: '/comparisons' });
    if (parts[1]) {
      const cmp = content.comparisons.find((c) => c.id === parts[1]);
      crumbs.push({ label: cmp?.title ?? parts[1], path: pathname });
    }
  } else if (parts[0] === 'errors') {
    crumbs.push({ label: 'Error Cookbook', path: '/errors' });
    if (parts[1]) {
      const err = content.errors.find((e) => e.id === parts[1]);
      crumbs.push({ label: err?.code ?? err?.title ?? parts[1], path: pathname });
    }
  } else {
    const labels: Record<string, string> = {
      syntax: 'Syntax Reference',
      snippets: 'Code Snippets',
      search: 'Global Search',
      bookmarks: 'Bookmarks',
      recent: 'Recently Viewed',
      notes: 'My Notes',
      studio: 'Content Studio',
      settings: 'Settings',
    };
    const first = parts[0] ?? '';
    crumbs.push({ label: labels[first] ?? first, path: pathname });
  }

  return crumbs;
}
