import React from 'react';
import { NavLink } from 'react-router-dom';
import {
  AlertTriangle,
  Bookmark,
  BookOpen,
  Boxes,
  Clock,
  Code2,
  Cpu,
  FilePlus2,
  FolderGit2,
  GitCompare,
  LayoutDashboard,
  Puzzle,
  Search,
  Server,
  Settings,
  ShieldCheck,
  Sparkles,
  StickyNote,
  Terminal,
  X,
  Zap,
} from 'lucide-react';
import { useVault } from '@/context/VaultContext';

const ICON_MAP: Record<string, React.ComponentType<{ className?: string }>> = {
  Terminal,
  ShieldCheck,
  Boxes,
  Puzzle,
  Cpu,
  Zap,
  Server,
  BookOpen,
};

interface SidebarProps {
  mobileOpen: boolean;
  onCloseMobile: () => void;
}

export function Sidebar({ mobileOpen, onCloseMobile }: SidebarProps) {
  const { content, pkm } = useVault();

  const linkClass = ({ isActive }: { isActive: boolean }) =>
    `group flex items-center justify-between rounded-md px-2.5 py-1.5 text-[13px] font-medium transition ${
      isActive
        ? 'bg-orange-500/15 text-orange-600 dark:text-orange-300'
        : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800/70 dark:hover:text-slate-100'
    }`;

  const navContent = (
    <div className="flex h-full flex-col overflow-y-auto px-3 py-4">
      <div className="mb-4 flex items-center justify-between px-2">
        <NavLink to="/" onClick={onCloseMobile} className="flex items-center gap-2.5">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-orange-500 to-amber-600 font-mono text-sm font-bold text-white shadow-sm">
            Rs
          </div>
          <div>
            <div className="text-sm font-bold tracking-tight text-slate-900 dark:text-white">RustVault</div>
            <div className="text-[10px] font-medium uppercase tracking-wider text-slate-500">
              Developer Reference
            </div>
          </div>
        </NavLink>
        <button
          type="button"
          onClick={onCloseMobile}
          className="rounded p-1 text-slate-500 hover:bg-slate-200 lg:hidden dark:hover:bg-slate-800"
          aria-label="Close sidebar"
        >
          <X className="h-4 w-4" />
        </button>
      </div>

      <nav className="space-y-5" aria-label="Primary Sidebar Navigation">
        <div className="space-y-0.5">
          <NavLink to="/" end className={linkClass} onClick={onCloseMobile}>
            <span className="flex items-center gap-2.5">
              <LayoutDashboard className="h-4 w-4" />
              Dashboard
            </span>
          </NavLink>
          <NavLink to="/topics" className={linkClass} onClick={onCloseMobile}>
            <span className="flex items-center gap-2.5">
              <BookOpen className="h-4 w-4" />
              Browse Topics
            </span>
            <span className="text-[11px] text-slate-400">{content.topics.length}</span>
          </NavLink>
          <NavLink to="/search" className={linkClass} onClick={onCloseMobile}>
            <span className="flex items-center gap-2.5">
              <Search className="h-4 w-4" />
              Global Search
            </span>
            <kbd className="rounded border border-slate-300 px-1 text-[10px] text-slate-400 dark:border-slate-700">
              ^K
            </kbd>
          </NavLink>
        </div>

        <div>
          <div className="mb-1.5 px-2.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400 dark:text-slate-500">
            Categories
          </div>
          <div className="space-y-0.5">
            {content.categories.map((cat) => {
              const Icon = ICON_MAP[cat.icon] ?? BookOpen;
              const count = content.topics.filter((t) => t.category === cat.id).length;
              return (
                <NavLink
                  key={cat.id}
                  to={`/category/${cat.id}`}
                  className={linkClass}
                  onClick={onCloseMobile}
                >
                  <span className="flex items-center gap-2.5 truncate">
                    <Icon className="h-4 w-4 shrink-0" />
                    <span className="truncate">{cat.title}</span>
                  </span>
                  <span className="text-[11px] text-slate-400">{count}</span>
                </NavLink>
              );
            })}
          </div>
        </div>

        <div>
          <div className="mb-1.5 px-2.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400 dark:text-slate-500">
            References & Tools
          </div>
          <div className="space-y-0.5">
            <NavLink to="/projects" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <FolderGit2 className="h-4 w-4" />
                Projects
              </span>
              <span className="text-[11px] text-slate-400">{content.projects.length}</span>
            </NavLink>
            <NavLink to="/syntax" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <Code2 className="h-4 w-4" />
                Syntax Reference
              </span>
              <span className="text-[11px] text-slate-400">{content.syntax.length}</span>
            </NavLink>
            <NavLink to="/comparisons" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <GitCompare className="h-4 w-4" />
                Comparisons
              </span>
              <span className="text-[11px] text-slate-400">{content.comparisons.length}</span>
            </NavLink>
            <NavLink to="/errors" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <AlertTriangle className="h-4 w-4" />
                Error Cookbook
              </span>
              <span className="text-[11px] text-slate-400">{content.errors.length}</span>
            </NavLink>
            <NavLink to="/snippets" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <Terminal className="h-4 w-4" />
                Code Snippets
              </span>
              <span className="text-[11px] text-slate-400">{content.snippets.length}</span>
            </NavLink>
            {pkm.preferences.enableOpencode ? (
              <NavLink to="/playground" className={linkClass} onClick={onCloseMobile}>
                <span className="flex items-center gap-2.5">
                  <Sparkles className="h-4 w-4" />
                  AI Playground
                </span>
              </NavLink>
            ) : null}
          </div>
        </div>

        <div>
          <div className="mb-1.5 px-2.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400 dark:text-slate-500">
            Personal Vault
          </div>
          <div className="space-y-0.5">
            <NavLink to="/bookmarks" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <Bookmark className="h-4 w-4" />
                Bookmarks
              </span>
              <span className="text-[11px] text-slate-400">{pkm.bookmarks.length}</span>
            </NavLink>
            <NavLink to="/recent" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <Clock className="h-4 w-4" />
                Recently Viewed
              </span>
              <span className="text-[11px] text-slate-400">{pkm.recentlyViewed.length}</span>
            </NavLink>
            <NavLink to="/notes" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <StickyNote className="h-4 w-4" />
                My Notes
              </span>
              <span className="text-[11px] text-slate-400">{pkm.notes.length}</span>
            </NavLink>
            <NavLink to="/studio" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <FilePlus2 className="h-4 w-4" />
                Content Studio
              </span>
            </NavLink>
            <NavLink to="/settings" className={linkClass} onClick={onCloseMobile}>
              <span className="flex items-center gap-2.5">
                <Settings className="h-4 w-4" />
                Settings
              </span>
            </NavLink>
          </div>
        </div>
      </nav>
    </div>
  );

  return (
    <>
      <aside className="hidden w-64 shrink-0 border-r border-slate-200 bg-white lg:block dark:border-slate-800 dark:bg-[#0d1320]">
        <div className="sticky top-0 h-screen">{navContent}</div>
      </aside>

      {mobileOpen ? (
        <div className="fixed inset-0 z-50 flex lg:hidden">
          <div className="fixed inset-0 bg-black/60 backdrop-blur-xs" onClick={onCloseMobile} />
          <aside className="relative z-10 w-72 border-r border-slate-200 bg-white dark:border-slate-800 dark:bg-[#0d1320]">
            {navContent}
          </aside>
        </div>
      ) : null}
    </>
  );
}
