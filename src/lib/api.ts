import { invoke } from '@tauri-apps/api/core';

export interface MoodDimension {
  id: number;
  name: string;
  emoji: string;
  color: string;
  min_label: string;
  max_label: string;
  order_index: number;
}

export interface MoodValue {
  dimension_id: number;
  value: number;
}

export interface Tag {
  id: number;
  name: string;
  color: string;
}

export interface EntryFull {
  id: number;
  date: string;
  dream_text: string;
  notes: string;
  created_at: string;
  updated_at: string;
  mood_values: MoodValue[];
  tags: Tag[];
}

export interface CalendarDay {
  date: string;
  avg_mood: number | null;
  has_dream: boolean;
}

export interface MoodPoint {
  date: string;
  value: number;
}

export interface DimHistory {
  dimension: MoodDimension;
  points: MoodPoint[];
}

export interface TagFrequency {
  tag: Tag;
  count: number;
}

export interface Stats {
  total_entries: number;
  streak: number;
  total_words: number;
  avg_mood: number | null;
}

export const api = {
  // entries
  getEntry: (date: string) =>
    invoke<EntryFull | null>('get_entry', { date }),
  saveEntryText: (date: string, dreamText: string, notes: string) =>
    invoke<void>('save_entry_text', { date, dreamText, notes }),
  setMoodValue: (date: string, dimensionId: number, value: number) =>
    invoke<void>('set_mood_value', { date, dimensionId, value }),
  setEntryTags: (date: string, tagIds: number[]) =>
    invoke<void>('set_entry_tags', { date, tagIds }),
  searchEntries: (query: string) =>
    invoke<EntryFull[]>('search_entries', { query }),
  deleteEntry: (date: string) =>
    invoke<void>('delete_entry', { date }),

  // calendar
  getCalendarData: (year: number, month: number) =>
    invoke<CalendarDay[]>('get_calendar_data', { year, month }),

  // dimensions
  getMoodDimensions: () =>
    invoke<MoodDimension[]>('get_mood_dimensions'),
  saveMoodDimension: (dim: Omit<MoodDimension, 'id'> & { id?: number }) =>
    invoke<MoodDimension>('save_mood_dimension', { dim }),
  deleteMoodDimension: (id: number) =>
    invoke<void>('delete_mood_dimension', { id }),
  reorderMoodDimensions: (ids: number[]) =>
    invoke<void>('reorder_mood_dimensions', { ids }),

  // tags
  getTags: () =>
    invoke<Tag[]>('get_tags'),
  saveTag: (tag: { id?: number; name: string; color: string }) =>
    invoke<Tag>('save_tag', { tag }),
  deleteTag: (id: number) =>
    invoke<void>('delete_tag', { id }),

  // settings
  getSettings: () =>
    invoke<Record<string, string>>('get_settings'),
  setSetting: (key: string, value: string) =>
    invoke<void>('set_setting', { key, value }),

  // patterns
  getMoodHistory: (days: number) =>
    invoke<DimHistory[]>('get_mood_history', { days }),
  getTagFrequencies: (days: number) =>
    invoke<TagFrequency[]>('get_tag_frequencies', { days }),
  getStats: () =>
    invoke<Stats>('get_stats'),
};
