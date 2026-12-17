import type { CustomContentBundle, PkmState } from '@/types/content';

const PKM_STORAGE_KEY = 'rustvault.pkm.v1';
const CUSTOM_CONTENT_KEY = 'rustvault.customContent.v1';

export const DEFAULT_PKM_STATE: PkmState = {
  bookmarks: [],
  favoriteSnippets: [],
  topicStatuses: {},
  customTagsByTopic: {},
  notes: [],
  recentlyViewed: [],
  searchHistory: [],
  preferences: {
    theme: 'dark',
    compactDensity: false,
    showLineNumbers: true,
    enableTts: true,
  },
};

export const EMPTY_CUSTOM_BUNDLE: CustomContentBundle = {
  categories: [],
  topics: [],
  syntax: [],
  comparisons: [],
  errors: [],
  snippets: [],
};

export function loadPkmState(): PkmState {
  try {
    const raw = localStorage.getItem(PKM_STORAGE_KEY);
    if (!raw) return DEFAULT_PKM_STATE;
    const parsed = JSON.parse(raw) as Partial<PkmState>;
    return {
      bookmarks: Array.isArray(parsed.bookmarks) ? parsed.bookmarks : [],
      favoriteSnippets: Array.isArray(parsed.favoriteSnippets) ? parsed.favoriteSnippets : [],
      topicStatuses: parsed.topicStatuses && typeof parsed.topicStatuses === 'object' ? parsed.topicStatuses : {},
      customTagsByTopic:
        parsed.customTagsByTopic && typeof parsed.customTagsByTopic === 'object' ? parsed.customTagsByTopic : {},
      notes: Array.isArray(parsed.notes) ? parsed.notes : [],
      recentlyViewed: Array.isArray(parsed.recentlyViewed) ? parsed.recentlyViewed : [],
      searchHistory: Array.isArray(parsed.searchHistory) ? parsed.searchHistory : [],
      preferences: {
        theme: parsed.preferences?.theme === 'light' ? 'light' : 'dark',
        compactDensity: Boolean(parsed.preferences?.compactDensity),
        showLineNumbers: parsed.preferences?.showLineNumbers ?? true,
        enableTts: parsed.preferences?.enableTts ?? true,
      },
    };
  } catch {
    return DEFAULT_PKM_STATE;
  }
}

export function savePkmState(state: PkmState): void {
  try {
    localStorage.setItem(PKM_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore quota errors cleanly
  }
}

export function loadCustomContent(): CustomContentBundle {
  try {
    const raw = localStorage.getItem(CUSTOM_CONTENT_KEY);
    if (!raw) return EMPTY_CUSTOM_BUNDLE;
    const parsed = JSON.parse(raw) as Partial<CustomContentBundle>;
    return {
      categories: Array.isArray(parsed.categories) ? parsed.categories : [],
      topics: Array.isArray(parsed.topics) ? parsed.topics : [],
      syntax: Array.isArray(parsed.syntax) ? parsed.syntax : [],
      comparisons: Array.isArray(parsed.comparisons) ? parsed.comparisons : [],
      errors: Array.isArray(parsed.errors) ? parsed.errors : [],
      snippets: Array.isArray(parsed.snippets) ? parsed.snippets : [],
    };
  } catch {
    return EMPTY_CUSTOM_BUNDLE;
  }
}

export function saveCustomContent(bundle: CustomContentBundle): void {
  try {
    localStorage.setItem(CUSTOM_CONTENT_KEY, JSON.stringify(bundle));
  } catch {
    // Ignore quota errors cleanly
  }
}

export function downloadTextFile(filename: string, content: string, mime = 'application/json'): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}
