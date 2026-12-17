import React, { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import { loadVaultContent, type VaultContent } from '@/lib/contentLoader';
import { buildSearchDocuments, RustVaultSearchIndex } from '@/lib/searchEngine';
import {
  EMPTY_CUSTOM_BUNDLE,
  loadCustomContent,
  loadPkmState,
  saveCustomContent,
  savePkmState,
} from '@/lib/storage';
import type {
  Category,
  ComparisonEntry,
  CustomContentBundle,
  ErrorEntry,
  PersonalNote,
  PkmState,
  RecentViewItem,
  SnippetEntry,
  SyntaxEntry,
  TopicEntry,
  TopicStudyStatus,
  UserPreferences,
} from '@/types/content';

interface VaultContextValue {
  content: VaultContent;
  customBundle: CustomContentBundle;
  searchIndex: RustVaultSearchIndex;
  pkm: PkmState;
  isCommandOpen: boolean;
  setCommandOpen: (open: boolean) => void;
  toggleBookmark: (topicId: string) => void;
  toggleFavoriteSnippet: (snippetId: string) => void;
  setTopicStatus: (topicId: string, status: TopicStudyStatus) => void;
  addCustomTag: (topicId: string, tag: string) => void;
  removeCustomTag: (topicId: string, tag: string) => void;
  upsertNote: (note: Omit<PersonalNote, 'id' | 'updatedAt'> & { id?: string }) => void;
  deleteNote: (id: string) => void;
  recordRecentView: (item: Omit<RecentViewItem, 'viewedAt'>) => void;
  recordSearchQuery: (query: string) => void;
  clearSearchHistory: () => void;
  updatePreferences: (patch: Partial<UserPreferences>) => void;
  saveCustomCategory: (cat: Category) => void;
  saveCustomTopic: (topic: TopicEntry) => void;
  saveCustomSyntax: (entry: SyntaxEntry) => void;
  saveCustomComparison: (entry: ComparisonEntry) => void;
  saveCustomError: (entry: ErrorEntry) => void;
  saveCustomSnippet: (entry: SnippetEntry) => void;
  importCustomBundle: (bundle: CustomContentBundle) => void;
  resetCustomBundle: () => void;
}

const VaultContext = createContext<VaultContextValue | null>(null);

export function VaultProvider({ children }: { children: React.ReactNode }) {
  const [pkm, setPkm] = useState<PkmState>(() => loadPkmState());
  const [customBundle, setCustomBundle] = useState<CustomContentBundle>(() => loadCustomContent());
  const [isCommandOpen, setCommandOpen] = useState(false);

  const content = useMemo(() => loadVaultContent(customBundle), [customBundle]);

  const searchIndex = useMemo(() => {
    const docs = buildSearchDocuments(content, pkm.notes);
    return new RustVaultSearchIndex(docs);
  }, [content, pkm.notes]);

  useEffect(() => {
    savePkmState(pkm);
  }, [pkm]);

  useEffect(() => {
    saveCustomContent(customBundle);
  }, [customBundle]);

  useEffect(() => {
    const root = document.documentElement;
    if (pkm.preferences.theme === 'dark') {
      root.classList.add('dark');
    } else {
      root.classList.remove('dark');
    }
  }, [pkm.preferences.theme]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setCommandOpen((prev) => !prev);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const toggleBookmark = useCallback((topicId: string) => {
    setPkm((prev) => {
      const exists = prev.bookmarks.includes(topicId);
      return {
        ...prev,
        bookmarks: exists ? prev.bookmarks.filter((id) => id !== topicId) : [topicId, ...prev.bookmarks],
      };
    });
  }, []);

  const toggleFavoriteSnippet = useCallback((snippetId: string) => {
    setPkm((prev) => {
      const exists = prev.favoriteSnippets.includes(snippetId);
      return {
        ...prev,
        favoriteSnippets: exists
          ? prev.favoriteSnippets.filter((id) => id !== snippetId)
          : [snippetId, ...prev.favoriteSnippets],
      };
    });
  }, []);

  const setTopicStatus = useCallback((topicId: string, status: TopicStudyStatus) => {
    setPkm((prev) => ({
      ...prev,
      topicStatuses: { ...prev.topicStatuses, [topicId]: status },
    }));
  }, []);

  const addCustomTag = useCallback((topicId: string, tag: string) => {
    const clean = tag.trim().toLowerCase();
    if (!clean) return;
    setPkm((prev) => {
      const existing = prev.customTagsByTopic[topicId] ?? [];
      if (existing.includes(clean)) return prev;
      return {
        ...prev,
        customTagsByTopic: {
          ...prev.customTagsByTopic,
          [topicId]: [...existing, clean],
        },
      };
    });
  }, []);

  const removeCustomTag = useCallback((topicId: string, tag: string) => {
    setPkm((prev) => ({
      ...prev,
      customTagsByTopic: {
        ...prev.customTagsByTopic,
        [topicId]: (prev.customTagsByTopic[topicId] ?? []).filter((t) => t !== tag),
      },
    }));
  }, []);

  const upsertNote = useCallback((note: Omit<PersonalNote, 'id' | 'updatedAt'> & { id?: string }) => {
    const now = new Date().toISOString();
    setPkm((prev) => {
      if (note.id) {
        return {
          ...prev,
          notes: prev.notes.map((n) => (n.id === note.id ? { ...n, ...note, updatedAt: now } : n)),
        };
      }
      const created: PersonalNote = {
        ...note,
        id: `note-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
        updatedAt: now,
      };
      return {
        ...prev,
        notes: [created, ...prev.notes],
      };
    });
  }, []);

  const deleteNote = useCallback((id: string) => {
    setPkm((prev) => ({
      ...prev,
      notes: prev.notes.filter((n) => n.id !== id),
    }));
  }, []);

  const recordRecentView = useCallback((item: Omit<RecentViewItem, 'viewedAt'>) => {
    const now = new Date().toISOString();
    setPkm((prev) => {
      const filtered = prev.recentlyViewed.filter((r) => !(r.kind === item.kind && r.id === item.id));
      return {
        ...prev,
        recentlyViewed: [{ ...item, viewedAt: now }, ...filtered].slice(0, 20),
      };
    });
  }, []);

  const recordSearchQuery = useCallback((query: string) => {
    const clean = query.trim();
    if (clean.length < 2) return;
    setPkm((prev) => {
      const filtered = prev.searchHistory.filter((q) => q.toLowerCase() !== clean.toLowerCase());
      return {
        ...prev,
        searchHistory: [clean, ...filtered].slice(0, 15),
      };
    });
  }, []);

  const clearSearchHistory = useCallback(() => {
    setPkm((prev) => ({ ...prev, searchHistory: [] }));
  }, []);

  const updatePreferences = useCallback((patch: Partial<UserPreferences>) => {
    setPkm((prev) => ({
      ...prev,
      preferences: { ...prev.preferences, ...patch },
    }));
  }, []);

  const saveCustomCategory = useCallback((cat: Category) => {
    setCustomBundle((prev) => ({
      ...prev,
      categories: [...prev.categories.filter((c) => c.id !== cat.id), cat],
    }));
  }, []);

  const saveCustomTopic = useCallback((topic: TopicEntry) => {
    setCustomBundle((prev) => ({
      ...prev,
      topics: [...prev.topics.filter((t) => t.id !== topic.id), { ...topic, isCustom: true }],
    }));
  }, []);

  const saveCustomSyntax = useCallback((entry: SyntaxEntry) => {
    setCustomBundle((prev) => ({
      ...prev,
      syntax: [...prev.syntax.filter((s) => s.id !== entry.id), { ...entry, isCustom: true }],
    }));
  }, []);

  const saveCustomComparison = useCallback((entry: ComparisonEntry) => {
    setCustomBundle((prev) => ({
      ...prev,
      comparisons: [...prev.comparisons.filter((c) => c.id !== entry.id), { ...entry, isCustom: true }],
    }));
  }, []);

  const saveCustomError = useCallback((entry: ErrorEntry) => {
    setCustomBundle((prev) => ({
      ...prev,
      errors: [...prev.errors.filter((e) => e.id !== entry.id), { ...entry, isCustom: true }],
    }));
  }, []);

  const saveCustomSnippet = useCallback((entry: SnippetEntry) => {
    setCustomBundle((prev) => ({
      ...prev,
      snippets: [...prev.snippets.filter((s) => s.id !== entry.id), { ...entry, isCustom: true }],
    }));
  }, []);

  const importCustomBundle = useCallback((bundle: CustomContentBundle) => {
    setCustomBundle((prev) => ({
      categories: [...prev.categories, ...bundle.categories],
      topics: [...prev.topics, ...bundle.topics],
      syntax: [...prev.syntax, ...bundle.syntax],
      comparisons: [...prev.comparisons, ...bundle.comparisons],
      errors: [...prev.errors, ...bundle.errors],
      snippets: [...prev.snippets, ...bundle.snippets],
    }));
  }, []);

  const resetCustomBundle = useCallback(() => {
    setCustomBundle(EMPTY_CUSTOM_BUNDLE);
  }, []);

  const value = useMemo<VaultContextValue>(
    () => ({
      content,
      customBundle,
      searchIndex,
      pkm,
      isCommandOpen,
      setCommandOpen,
      toggleBookmark,
      toggleFavoriteSnippet,
      setTopicStatus,
      addCustomTag,
      removeCustomTag,
      upsertNote,
      deleteNote,
      recordRecentView,
      recordSearchQuery,
      clearSearchHistory,
      updatePreferences,
      saveCustomCategory,
      saveCustomTopic,
      saveCustomSyntax,
      saveCustomComparison,
      saveCustomError,
      saveCustomSnippet,
      importCustomBundle,
      resetCustomBundle,
    }),
    [
      content,
      customBundle,
      searchIndex,
      pkm,
      isCommandOpen,
      toggleBookmark,
      toggleFavoriteSnippet,
      setTopicStatus,
      addCustomTag,
      removeCustomTag,
      upsertNote,
      deleteNote,
      recordRecentView,
      recordSearchQuery,
      clearSearchHistory,
      updatePreferences,
      saveCustomCategory,
      saveCustomTopic,
      saveCustomSyntax,
      saveCustomComparison,
      saveCustomError,
      saveCustomSnippet,
      importCustomBundle,
      resetCustomBundle,
    ],
  );

  return <VaultContext.Provider value={value}>{children}</VaultContext.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components
export function useVault(): VaultContextValue {
  const ctx = useContext(VaultContext);
  if (!ctx) throw new Error('useVault must be used within VaultProvider');
  return ctx;
}
