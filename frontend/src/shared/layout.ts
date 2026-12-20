// Modular pages (ADR-0022): every page is a list of sections that can be switched off and reordered in
// Settings → Seiten. The saved list only holds what the user changed; this file knows the built-in order.
import type { PageLayouts, UserPreferences } from './ipc/api';

export type PageId = keyof PageLayouts;

export interface SectionState {
  id: string;
  visible: boolean;
}

/** Built-in order of every page's sections. New sections are added here and appear in their place. */
export const PAGE_SECTIONS = {
  // "Stille Bühne" (2026-12-20): stage, its recent cards, installed games, "Für dich", collections, wishlist, Steam teaser.
  start: ['hero', 'continue', 'installed', 'forYou', 'collections', 'wishlist', 'discover'],
  // Big Picture: the stage plus one tile row at a time; "installed" carries the recent games first.
  home: ['hero', 'installed', 'forYou', 'favorites', 'collections', 'allGames'],
  game: ['collections', 'history', 'achievements', 'media', 'storeInfo', 'market', 'tools'],
} as const satisfies Record<PageId, readonly string[]>;

export type SectionId<P extends PageId> = (typeof PAGE_SECTIONS)[P][number];

/**
 * The page's sections in the user's order. Saved entries with unknown IDs are skipped (a section that no
 * longer exists); built-in sections the saved list lacks come in after their built-in predecessor, visible.
 */
export function resolveLayout(page: PageId, saved: readonly SectionState[] = []): SectionState[] {
  const known: readonly string[] = PAGE_SECTIONS[page];
  const result: SectionState[] = [];
  for (const entry of saved) {
    if (known.includes(entry.id) && !result.some(section => section.id === entry.id)) result.push({ id: entry.id, visible: entry.visible });
  }
  known.forEach((id, index) => {
    if (result.some(section => section.id === id)) return;
    const before = known.slice(0, index).reverse().find(other => result.some(section => section.id === other));
    const at = before === undefined ? 0 : result.findIndex(section => section.id === before) + 1;
    result.splice(at, 0, { id, visible: true });
  });
  return result;
}

/** Moves one section up (-1) or down (+1); at the edge nothing changes. */
export function moveSection(layout: SectionState[], id: string, delta: -1 | 1): SectionState[] {
  const from = layout.findIndex(section => section.id === id);
  const to = from + delta;
  if (from < 0 || to < 0 || to >= layout.length) return layout;
  const next = [...layout];
  [next[from], next[to]] = [next[to], next[from]];
  return next;
}

export function setSectionVisible(layout: SectionState[], id: string, visible: boolean): SectionState[] {
  return layout.map(section => section.id === id ? { ...section, visible } : section);
}

/**
 * The switch outside the page layout a section also depends on (a module or a library setting), if any.
 * A section shows only when it is visible in the layout and this switch is on.
 */
export function featureSwitch(page: PageId, id: string): keyof UserPreferences | null {
  if (id === 'continue') return 'continuePlaying';
  if (id === 'wishlist') return 'showStore';
  if (id === 'collections') return page === 'game' ? null : 'collectionShelves';
  // "discover" depends on two switches (Store, Gratis-Spiele); the section shows whatever of them is on.
  if (id === 'market') return 'marketData';
  return null;
}

/** Visible sections in order, after the layout and the feature switches. */
export function visibleSections(page: PageId, preferences: UserPreferences): string[] {
  return resolveLayout(page, preferences.pageLayouts[page])
    .filter(section => {
      if (!section.visible) return false;
      const feature = featureSwitch(page, section.id);
      return feature === null || preferences[feature] === true;
    })
    .map(section => section.id);
}
