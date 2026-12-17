import type {
  Category,
  ComparisonEntry,
  CustomContentBundle,
  ErrorEntry,
  SnippetEntry,
  SyntaxEntry,
  TopicEntry,
} from '@/types/content';

export interface ValidationResult {
  valid: boolean;
  errors: string[];
}

function isNonEmptyString(val: unknown): val is string {
  return typeof val === 'string' && val.trim().length > 0;
}

function isStringArray(val: unknown): val is string[] {
  return Array.isArray(val) && val.every((x) => typeof x === 'string');
}

export function validateCategory(cat: unknown, existingIds: Set<string>): ValidationResult {
  const errors: string[] = [];
  if (!cat || typeof cat !== 'object') {
    return { valid: false, errors: ['Category must be an object.'] };
  }
  const c = cat as Partial<Category>;
  if (!isNonEmptyString(c.id) || !/^[a-z0-9-]+$/.test(c.id)) {
    errors.push('Category id must be kebab-case (lowercase letters, digits, hyphens).');
  } else if (existingIds.has(c.id)) {
    errors.push(`Category id "${c.id}" already exists.`);
  }
  if (!isNonEmptyString(c.title)) errors.push('Category title is required.');
  if (!isNonEmptyString(c.description)) errors.push('Category description is required.');
  return { valid: errors.length === 0, errors };
}

export function validateTopic(
  topic: Partial<TopicEntry>,
  validCategoryIds: Set<string>,
  validTopicIds: Set<string>,
): ValidationResult {
  const errors: string[] = [];
  if (!isNonEmptyString(topic.id) || !/^[a-z0-9-]+$/.test(topic.id)) {
    errors.push('Topic id must be kebab-case (e.g., rust-traits).');
  }
  if (!isNonEmptyString(topic.title)) errors.push('Title is required.');
  if (!isNonEmptyString(topic.shortDescription)) errors.push('Short description is required.');
  if (!isNonEmptyString(topic.category) || !validCategoryIds.has(topic.category)) {
    errors.push(`Category "${topic.category ?? ''}" does not exist.`);
  }
  if (!topic.difficulty || !['beginner', 'intermediate', 'advanced'].includes(topic.difficulty)) {
    errors.push('Difficulty must be beginner, intermediate, or advanced.');
  }
  if (!isStringArray(topic.tags) || topic.tags.length === 0) {
    errors.push('At least one tag is required.');
  }
  if (!isNonEmptyString(topic.body)) errors.push('Topic Markdown body is required.');
  for (const rel of topic.related ?? []) {
    if (rel !== topic.id && !validTopicIds.has(rel)) {
      errors.push(`Related topic "${rel}" was not found.`);
    }
  }
  return { valid: errors.length === 0, errors };
}

export function validateSyntax(
  entry: Partial<SyntaxEntry>,
  validCategoryIds: Set<string>,
  validTopicIds: Set<string>,
): ValidationResult {
  const errors: string[] = [];
  if (!isNonEmptyString(entry.id)) errors.push('Syntax id is required.');
  if (!isNonEmptyString(entry.title)) errors.push('Syntax title is required.');
  if (!isNonEmptyString(entry.group)) errors.push('Syntax group is required.');
  if (!isNonEmptyString(entry.category) || !validCategoryIds.has(entry.category)) {
    errors.push('Valid category is required.');
  }
  if (!isNonEmptyString(entry.minimalTemplate)) errors.push('Minimal template is required.');
  if (!isNonEmptyString(entry.example)) errors.push('Realistic example is required.');
  if (!isNonEmptyString(entry.explanation)) errors.push('Explanation is required.');
  if (!isNonEmptyString(entry.topicId) || !validTopicIds.has(entry.topicId)) {
    errors.push(`Linked topicId "${entry.topicId ?? ''}" does not exist.`);
  }
  return { valid: errors.length === 0, errors };
}

export function validateComparison(
  entry: Partial<ComparisonEntry>,
  validCategoryIds: Set<string>,
): ValidationResult {
  const errors: string[] = [];
  if (!isNonEmptyString(entry.id)) errors.push('Comparison id is required.');
  if (!isNonEmptyString(entry.title)) errors.push('Comparison title is required.');
  if (!isNonEmptyString(entry.category) || !validCategoryIds.has(entry.category)) {
    errors.push('Valid category is required.');
  }
  if (!isNonEmptyString(entry.leftLabel) || !isNonEmptyString(entry.rightLabel)) {
    errors.push('Left and right labels are required.');
  }
  if (!isNonEmptyString(entry.definition)) errors.push('Definition is required.');
  if (!isNonEmptyString(entry.syntaxExamples)) errors.push('Syntax examples are required.');
  return { valid: errors.length === 0, errors };
}

export function validateErrorEntry(
  entry: Partial<ErrorEntry>,
  validCategoryIds: Set<string>,
): ValidationResult {
  const errors: string[] = [];
  if (!isNonEmptyString(entry.id)) errors.push('Error id is required.');
  if (!isNonEmptyString(entry.title)) errors.push('Error title is required.');
  if (!isNonEmptyString(entry.category) || !validCategoryIds.has(entry.category)) {
    errors.push('Valid category is required.');
  }
  if (!isNonEmptyString(entry.meaning)) errors.push('Meaning is required.');
  if (!isNonEmptyString(entry.incorrectCode) || !isNonEmptyString(entry.correctedCode)) {
    errors.push('Both incorrectCode and correctedCode are required.');
  }
  return { valid: errors.length === 0, errors };
}

export function validateSnippet(
  entry: Partial<SnippetEntry>,
  validCategoryIds: Set<string>,
): ValidationResult {
  const errors: string[] = [];
  if (!isNonEmptyString(entry.id)) errors.push('Snippet id is required.');
  if (!isNonEmptyString(entry.title)) errors.push('Snippet title is required.');
  if (!isNonEmptyString(entry.category) || !validCategoryIds.has(entry.category)) {
    errors.push('Valid category is required.');
  }
  if (!isNonEmptyString(entry.code)) errors.push('Snippet code is required.');
  if (!isNonEmptyString(entry.explanation)) errors.push('Snippet explanation is required.');
  return { valid: errors.length === 0, errors };
}

export function validateCustomBundle(raw: unknown): {
  valid: boolean;
  bundle?: CustomContentBundle;
  errors: string[];
} {
  if (!raw || typeof raw !== 'object') {
    return { valid: false, errors: ['Imported JSON must be an object.'] };
  }
  const obj = raw as Partial<CustomContentBundle>;
  const bundle: CustomContentBundle = {
    categories: Array.isArray(obj.categories) ? obj.categories : [],
    topics: Array.isArray(obj.topics) ? obj.topics : [],
    syntax: Array.isArray(obj.syntax) ? obj.syntax : [],
    comparisons: Array.isArray(obj.comparisons) ? obj.comparisons : [],
    errors: Array.isArray(obj.errors) ? obj.errors : [],
    snippets: Array.isArray(obj.snippets) ? obj.snippets : [],
  };
  const errors: string[] = [];
  for (const t of bundle.topics) {
    if (!isNonEmptyString(t.id) || !isNonEmptyString(t.title) || !isNonEmptyString(t.body)) {
      errors.push(`Invalid custom topic entry (${t.id ?? 'unknown'}).`);
    }
  }
  for (const s of bundle.syntax) {
    if (!isNonEmptyString(s.id) || !isNonEmptyString(s.title) || !isNonEmptyString(s.example)) {
      errors.push(`Invalid custom syntax entry (${s.id ?? 'unknown'}).`);
    }
  }
  for (const sn of bundle.snippets) {
    if (!isNonEmptyString(sn.id) || !isNonEmptyString(sn.title) || !isNonEmptyString(sn.code)) {
      errors.push(`Invalid custom snippet entry (${sn.id ?? 'unknown'}).`);
    }
  }
  return { valid: errors.length === 0, bundle, errors };
}
