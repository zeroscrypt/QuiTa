import { untrack } from 'svelte';
import type { SearchResult } from '$lib/types';
import { tabStore } from './tabStore.svelte';
import * as taskService from '$services/taskService';

export class SearchStore {
  constructor(private showError: (error: unknown) => void) {}

  searchQuery = $state('');
  searchResult = $state<SearchResult | null>(null);
  searching = $state(false);

  private searchRequestId = 0;

  async search(query: string): Promise<void> {
    this.searchQuery = query;
    const trimmed = query.trim();
    if (trimmed.length === 0) {
      this.searchRequestId++;
      this.searchResult = null;
      this.searching = false;
      return;
    }
    const tabId = untrack(() => tabStore.activeTabId);
    // Guard against out-of-order responses while typing fast.
    const requestId = ++this.searchRequestId;
    this.searching = true;
    try {
      const result = await taskService.searchTasks(trimmed, tabId);
      if (requestId !== this.searchRequestId) return;
      this.searchResult = result;
    } catch (e) {
      if (requestId !== this.searchRequestId) return;
      this.showError(e);
      this.searchResult = null;
    } finally {
      if (requestId === this.searchRequestId) this.searching = false;
    }
  }

  clearSearch(): void {
    this.searchQuery = '';
    this.searchResult = null;
    this.searching = false;
    this.searchRequestId++;
  }

  /**
   * Re-runs the active query against the current tab. Does nothing when the
   * search is empty — the list is reloaded separately, and doing it here too
   * would issue two `list_tasks` calls per tab switch.
   */
  async refreshSearch(): Promise<void> {
    const query = untrack(() => this.searchQuery);
    if (query.trim().length > 0) await this.search(query);
  }
}
