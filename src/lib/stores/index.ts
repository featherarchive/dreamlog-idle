import { writable, get } from 'svelte/store';
import { api, type MoodDimension, type Tag } from '$lib/api';

export const dimensions = writable<MoodDimension[]>([]);
export const tags = writable<Tag[]>([]);
export const settings = writable<Record<string, string>>({
  theme: 'dark',
  accent: '#7c3aed',
  font: 'system',
  radius: '12',
  density: 'comfortable',
});

export async function loadGlobalState() {
  const [dims, tgs, s] = await Promise.all([
    api.getMoodDimensions(),
    api.getTags(),
    api.getSettings(),
  ]);
  dimensions.set(dims);
  tags.set(tgs);
  settings.set(s);
  applyTheme(s);
}

export function applyTheme(s: Record<string, string>) {
  const html = document.documentElement;
  html.setAttribute('data-theme', s.theme ?? 'dark');
  html.setAttribute('data-density', s.density ?? 'comfortable');
  html.setAttribute('data-font', s.font ?? 'system');
  html.style.setProperty('--accent', s.accent ?? '#7c3aed');
  html.style.setProperty('--accent2', adjustColor(s.accent ?? '#7c3aed', 20));
  html.style.setProperty('--radius', (s.radius ?? '12') + 'px');
  const r = parseInt(s.radius ?? '12');
  html.style.setProperty('--radius-sm', Math.max(4, r - 4) + 'px');
  html.style.setProperty('--radius-lg', (r + 8) + 'px');
}

function adjustColor(hex: string, amount: number): string {
  try {
    const n = parseInt(hex.slice(1), 16);
    const r = Math.min(255, ((n >> 16) & 0xff) + amount);
    const g = Math.min(255, ((n >> 8) & 0xff) + amount);
    const b = Math.min(255, (n & 0xff) + amount);
    return `#${((r << 16) | (g << 8) | b).toString(16).padStart(6, '0')}`;
  } catch {
    return hex;
  }
}

export function todayStr(): string {
  return new Date().toISOString().slice(0, 10);
}

export function formatDate(iso: string): string {
  const d = new Date(iso + 'T00:00:00');
  return d.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });
}

export function formatDateShort(iso: string): string {
  const d = new Date(iso + 'T00:00:00');
  return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
}

export function prevDay(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number);
  const date = new Date(Date.UTC(y, m - 1, d - 1));
  return date.toISOString().slice(0, 10);
}

export function nextDay(iso: string): string {
  const [y, m, d] = iso.split('-').map(Number);
  const date = new Date(Date.UTC(y, m - 1, d + 1));
  return date.toISOString().slice(0, 10);
}

export function moodColor(value: number | null): string {
  if (value === null) return 'transparent';
  const t = value / 10;
  const r = Math.round(239 + (16 - 239) * t);
  const g = Math.round(68  + (185 - 68) * t);
  const b = Math.round(68  + (129 - 68) * t);
  return `rgba(${r},${g},${b},0.7)`;
}
