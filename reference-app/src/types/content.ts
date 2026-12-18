export type Difficulty = 'beginner' | 'intermediate' | 'advanced';

export interface Category {
  id: string;
  title: string;
  description: string;
  icon: string;
  order: number;
}

export interface OfficialDocLink {
  title: string;
  url: string;
}

export interface TopicFrontmatter {
  id: string;
  title: string;
  shortDescription: string;
  category: string;
  difficulty: Difficulty;
  tags: string[];
  aliases: string[];
  prerequisites: string[];
  related: string[];
  projects: string[];
  lastUpdated: string;
  officialDocs: OfficialDocLink[];
}

export interface TopicSectionHeading {
  id: string;
  text: string;
  level: number;
}

export interface TopicEntry extends TopicFrontmatter {
  body: string;
  headings: TopicSectionHeading[];
  codeBlocks: string[];
  isCustom?: boolean;
}

export interface SyntaxEntry {
  id: string;
  title: string;
  category: string;
  group: string;
  minimalTemplate: string;
  example: string;
  explanation: string;
  commonMistake: string;
  topicId: string;
  tags: string[];
  sourceProject?: string | null;
  isCustom?: boolean;
}

export interface ComparisonRow {
  aspect: string;
  left: string;
  right: string;
  third?: string;
}

export interface ComparisonEntry {
  id: string;
  title: string;
  category: string;
  summary: string;
  leftLabel: string;
  rightLabel: string;
  thirdLabel?: string;
  definition: string;
  comparisonTable: ComparisonRow[];
  syntaxExamples: string;
  memoryAndOwnership: string;
  performanceConsiderations: string;
  recommendedUsage: string;
  commonMistakes: string;
  practicalExample: string;
  relatedTopics: string[];
  tags: string[];
  isCustom?: boolean;
}

export interface ErrorEntry {
  id: string;
  code?: string;
  title: string;
  category: string;
  diagnosticLabel: string;
  representativeDiagnostic: string;
  meaning: string;
  whyItHappens: string;
  incorrectCode: string;
  correctedCode: string;
  fixExplanation: string;
  relatedTopics: string[];
  tags: string[];
  isCustom?: boolean;
}

export interface SnippetEntry {
  id: string;
  title: string;
  category: string;
  description: string;
  language: 'rust' | 'sql' | 'toml';
  tags: string[];
  code: string;
  explanation: string;
  whenToUse: string;
  relatedTopics: string[];
  sourceProject?: string | null;
  isCustom?: boolean;
}

export interface ProjectDependency {
  name: string;
  req: string;
  features: string[];
  kind: string;
}

export interface ProjectTarget {
  name: string;
  kind: string[];
  srcPath: string;
}

export interface ProjectFileInfo {
  relativePath: string;
  repoPath: string;
  kind: 'manifest' | 'readme' | 'rust' | 'migration' | 'other';
  lines: number;
  bytes: number;
}

export interface ProjectExcerpt {
  label: string;
  lines: string;
  code: string;
}

export interface ProjectFileGuide {
  responsibility: string;
  symbols: string[];
  concepts: string[];
  excerpts: ProjectExcerpt[];
}

export interface ProjectConceptLink {
  label: string;
  topicId: string;
}

export interface ProjectGuide {
  description: string;
  concepts: ProjectConceptLink[];
  commands: string[];
  notes: string[];
  fileGuides: Record<string, ProjectFileGuide>;
}

export interface ProjectEntry {
  id: string;
  lessonNumber: number;
  title: string;
  packageName: string;
  version: string;
  edition: string;
  directory: string;
  absoluteDirectory: string;
  readmeSummary: string;
  dependencies: ProjectDependency[];
  targets: ProjectTarget[];
  files: ProjectFileInfo[];
  totalLines: number;
  guide?: ProjectGuide;
}

export interface QuickShortcut {
  id: string;
  question: string;
  targetType: 'topic' | 'syntax';
  targetId: string;
  badge: string;
}

export interface CommonPattern {
  id: string;
  title: string;
  summary: string;
  snippetId: string;
  topicId: string;
}

export interface GlossaryItem {
  term: string;
  definition: string;
  topicId: string;
}

export interface PatternsBundle {
  quickShortcuts: QuickShortcut[];
  commonPatterns: CommonPattern[];
  glossary: GlossaryItem[];
}

export interface CustomContentBundle {
  categories: Category[];
  topics: TopicEntry[];
  syntax: SyntaxEntry[];
  comparisons: ComparisonEntry[];
  errors: ErrorEntry[];
  snippets: SnippetEntry[];
}

export interface PersonalNote {
  id: string;
  targetType: 'topic' | 'project' | 'error' | 'comparison' | 'general';
  targetId: string;
  title: string;
  body: string;
  tags: string[];
  updatedAt: string;
}

export type TopicStudyStatus = 'none' | 'understood' | 'revision';

export interface RecentViewItem {
  kind: 'topic' | 'project' | 'comparison' | 'error' | 'snippet';
  id: string;
  title: string;
  url: string;
  viewedAt: string;
}

export type OpencodeConnectionMode = 'auto' | 'proxy' | 'direct';

export interface UserPreferences {
  theme: 'dark' | 'light';
  compactDensity: boolean;
  showLineNumbers: boolean;
  enableTts: boolean;
  enableOpencode: boolean;
  opencodeConnectionMode: OpencodeConnectionMode;
  opencodeBaseUrl: string;
  opencodeModel: string;
}

export interface PkmState {
  bookmarks: string[]; // topic IDs
  favoriteSnippets: string[]; // snippet IDs
  topicStatuses: Record<string, TopicStudyStatus>;
  customTagsByTopic: Record<string, string[]>;
  notes: PersonalNote[];
  recentlyViewed: RecentViewItem[];
  searchHistory: string[];
  preferences: UserPreferences;
}
