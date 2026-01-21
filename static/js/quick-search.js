/**
 * Quick Search Component (Cmd+K)
 * Global search across entities, categories, and tags
 */

const QuickSearch = {
    isOpen: false,
    selectedIndex: -1,
    results: [],
    debounceTimer: null,
    recentSearches: [],

    /**
     * Initialize quick search
     */
    init: function() {
        this.loadRecentSearches();
        this.bindEvents();
    },

    /**
     * Bind events
     */
    bindEvents: function() {
        const $input = $('#quick-search-input');

        // Input handling
        $input.on('input', () => this.onInput());
        $input.on('keydown', (e) => this.onKeydown(e));

        // Close on clicking outside
        $('#quick-search-modal').on('click', (e) => {
            if ($(e.target).is('#quick-search-modal')) {
                this.close();
            }
        });
    },

    /**
     * Open the search modal
     */
    open: function() {
        if (!App.currentTenant) {
            App.showToast('Please select a tenant first', 'error');
            return;
        }

        this.isOpen = true;
        this.selectedIndex = -1;
        this.results = [];

        $('#quick-search-modal').addClass('show');
        $('#quick-search-input').val('').focus();

        // Show recent searches
        this.renderRecentSearches();

        // Show quick search button
        $('#btn-quick-search').removeClass('hidden');
    },

    /**
     * Close the search modal
     */
    close: function() {
        this.isOpen = false;
        $('#quick-search-modal').removeClass('show');
        $('#quick-search-input').val('');
    },

    /**
     * Handle input
     */
    onInput: function() {
        const query = $('#quick-search-input').val().trim();

        // Debounce search
        clearTimeout(this.debounceTimer);

        if (!query) {
            this.renderRecentSearches();
            return;
        }

        if (query.length < 2) {
            this.renderResults([]);
            return;
        }

        this.debounceTimer = setTimeout(() => {
            this.search(query);
        }, 200);
    },

    /**
     * Handle keyboard navigation
     */
    onKeydown: function(e) {
        switch (e.key) {
            case 'ArrowDown':
                e.preventDefault();
                this.selectNext();
                break;
            case 'ArrowUp':
                e.preventDefault();
                this.selectPrevious();
                break;
            case 'Enter':
                e.preventDefault();
                this.selectCurrent();
                break;
            case 'Escape':
                e.preventDefault();
                this.close();
                break;
        }
    },

    /**
     * Select next result
     */
    selectNext: function() {
        if (this.results.length === 0) return;
        this.selectedIndex = Math.min(this.selectedIndex + 1, this.results.length - 1);
        this.updateSelection();
    },

    /**
     * Select previous result
     */
    selectPrevious: function() {
        if (this.results.length === 0) return;
        this.selectedIndex = Math.max(this.selectedIndex - 1, 0);
        this.updateSelection();
    },

    /**
     * Update visual selection
     */
    updateSelection: function() {
        $('.quick-search-result').removeClass('selected');

        if (this.selectedIndex >= 0) {
            const $item = $(`.quick-search-result[data-index="${this.selectedIndex}"]`);
            $item.addClass('selected');

            // Scroll into view
            const $container = $('#quick-search-results');
            const containerTop = $container.scrollTop();
            const containerBottom = containerTop + $container.height();
            const itemTop = $item.position().top + containerTop;
            const itemBottom = itemTop + $item.outerHeight();

            if (itemTop < containerTop) {
                $container.scrollTop(itemTop);
            } else if (itemBottom > containerBottom) {
                $container.scrollTop(itemBottom - $container.height());
            }
        }
    },

    /**
     * Select current result
     */
    selectCurrent: function() {
        if (this.selectedIndex < 0 || this.selectedIndex >= this.results.length) {
            return;
        }

        const result = this.results[this.selectedIndex];
        this.navigateToResult(result);
    },

    /**
     * Search across resources
     */
    search: async function(query) {
        const $results = $('#quick-search-results');
        $results.html('<div class="p-4 text-center text-gray-500">Searching...</div>');

        try {
            const tenant = App.currentTenant;
            const results = [];

            // Search entities, categories, and tags in parallel
            const [entitiesRes, categoriesRes, tagsRes] = await Promise.all([
                API.entities.list(tenant, { q: query }).catch(() => ({ data: [] })),
                API.categories.list(tenant).catch(() => ({ data: [] })),
                API.tags.list(tenant).catch(() => ({ data: [] }))
            ]);

            // Process entities
            const entities = (entitiesRes.data || entitiesRes || []).slice(0, 5);
            entities.forEach(e => {
                results.push({
                    type: 'entity',
                    id: e.id,
                    external_id: e.external_id,
                    title: e.external_id,
                    subtitle: `Entity - ${e.status || 'draft'}`,
                    icon: '&#128196;'
                });
            });

            // Process categories (filter by query)
            const categories = (categoriesRes.data || categoriesRes || [])
                .filter(c => c.name.toLowerCase().includes(query.toLowerCase()) ||
                            c.external_id.toLowerCase().includes(query.toLowerCase()))
                .slice(0, 3);
            categories.forEach(c => {
                results.push({
                    type: 'category',
                    id: c.id,
                    external_id: c.external_id,
                    title: c.name,
                    subtitle: `Category - v${c.version}`,
                    icon: '&#128193;'
                });
            });

            // Process tags (filter by query)
            const tags = (tagsRes.data || tagsRes || [])
                .filter(t => t.name.toLowerCase().includes(query.toLowerCase()) ||
                            t.external_id.toLowerCase().includes(query.toLowerCase()))
                .slice(0, 3);
            tags.forEach(t => {
                results.push({
                    type: 'tag',
                    id: t.id,
                    external_id: t.external_id,
                    title: t.name,
                    subtitle: 'Tag',
                    icon: '&#127991;'
                });
            });

            this.results = results;
            this.selectedIndex = results.length > 0 ? 0 : -1;
            this.renderResults(results, query);
        } catch (error) {
            console.error('Search error:', error);
            $results.html('<div class="p-4 text-center text-red-500">Search failed</div>');
        }
    },

    /**
     * Render search results
     */
    renderResults: function(results, query) {
        const $results = $('#quick-search-results');

        if (results.length === 0) {
            $results.html(`
                <div class="p-6 text-center text-gray-500">
                    <p>No results found${query ? ' for "' + this.escapeHtml(query) + '"' : ''}</p>
                </div>
            `);
            return;
        }

        const html = results.map((result, index) => `
            <div class="quick-search-result px-4 py-3 cursor-pointer flex items-center gap-3 ${index === this.selectedIndex ? 'selected' : ''}"
                 data-index="${index}" onclick="QuickSearch.navigateToResult(QuickSearch.results[${index}])">
                <span class="text-xl">${result.icon}</span>
                <div class="flex-1 min-w-0">
                    <div class="font-medium text-gray-800 truncate">${this.escapeHtml(result.title)}</div>
                    <div class="text-xs text-gray-500">${this.escapeHtml(result.subtitle)}</div>
                </div>
                <span class="text-xs text-gray-400">${result.type}</span>
            </div>
        `).join('');

        $results.html(html);
    },

    /**
     * Render recent searches
     */
    renderRecentSearches: function() {
        const $results = $('#quick-search-results');

        if (this.recentSearches.length === 0) {
            $results.html('<div class="p-4 text-center text-gray-500">Type to search...</div>');
            return;
        }

        const recentHtml = this.recentSearches.map((item, index) => `
            <div class="quick-search-result px-4 py-3 cursor-pointer flex items-center gap-3"
                 data-index="${index}" onclick="QuickSearch.navigateToRecent(${index})">
                <span class="text-gray-400">&#128337;</span>
                <div class="flex-1 min-w-0">
                    <div class="text-gray-700 truncate">${this.escapeHtml(item.title)}</div>
                    <div class="text-xs text-gray-500">${this.escapeHtml(item.subtitle)}</div>
                </div>
                <button class="text-gray-400 hover:text-red-500" onclick="event.stopPropagation(); QuickSearch.removeRecent(${index})">
                    &times;
                </button>
            </div>
        `).join('');

        $results.html(`
            <div class="px-4 py-2 bg-gray-50 text-xs font-medium text-gray-500 uppercase">Recent</div>
            ${recentHtml}
        `);
    },

    /**
     * Navigate to a search result
     */
    navigateToResult: function(result) {
        // Save to recent
        this.addToRecent(result);

        // Close modal
        this.close();

        // Navigate based on type
        switch (result.type) {
            case 'entity':
                window.location.hash = 'entities';
                setTimeout(() => App.editItem(result.id), 100);
                break;
            case 'category':
                window.location.hash = 'categories';
                setTimeout(() => App.editItem(result.id), 100);
                break;
            case 'tag':
                window.location.hash = 'tags';
                setTimeout(() => App.editItem(result.id), 100);
                break;
        }
    },

    /**
     * Navigate to a recent search item
     */
    navigateToRecent: function(index) {
        const item = this.recentSearches[index];

        if (item) {
            this.navigateToResult(item);
        }
    },

    /**
     * Add item to recent searches
     */
    addToRecent: function(item) {
        // Remove if already exists
        this.recentSearches = this.recentSearches.filter(r =>
            !(r.type === item.type && r.id === item.id)
        );

        // Add to front
        this.recentSearches.unshift(item);

        // Keep only last 10
        this.recentSearches = this.recentSearches.slice(0, 10);

        // Save to localStorage
        this.saveRecentSearches();
    },

    /**
     * Remove item from recent searches
     */
    removeRecent: function(index) {
        this.recentSearches.splice(index, 1);
        this.saveRecentSearches();
        this.renderRecentSearches();
    },

    /**
     * Save recent searches to localStorage
     */
    saveRecentSearches: function() {
        try {
            localStorage.setItem('pmp_recent_searches', JSON.stringify(this.recentSearches));
        } catch (e) {
            console.error('Failed to save recent searches:', e);
        }
    },

    /**
     * Load recent searches from localStorage
     */
    loadRecentSearches: function() {
        try {
            const stored = localStorage.getItem('pmp_recent_searches');

            if (stored) {
                this.recentSearches = JSON.parse(stored);
            }
        } catch (e) {
            console.error('Failed to load recent searches:', e);
            this.recentSearches = [];
        }
    },

    /**
     * Escape HTML special characters
     */
    escapeHtml: function(str) {
        if (!str) return '';
        return String(str)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
    }
};

// Initialize when document is ready
$(document).ready(() => QuickSearch.init());
