/**
 * Autosave Component
 * Automatically saves drafts to localStorage
 */

const Autosave = {
    autosaveTimer: null,
    autosaveDelay: 30000, // 30 seconds
    lastSaveTime: null,
    isDirty: false,

    /**
     * Initialize autosave
     */
    init: function() {
        this.bindEvents();
    },

    /**
     * Bind form change events
     */
    bindEvents: function() {
        // Track changes in modal forms
        $(document).on('input change', '#modal-body input, #modal-body textarea, #modal-body select', () => {
            this.markDirty();
        });
    },

    /**
     * Mark form as dirty (has unsaved changes)
     */
    markDirty: function() {
        this.isDirty = true;
        this.scheduleAutosave();
    },

    /**
     * Schedule an autosave
     */
    scheduleAutosave: function() {
        clearTimeout(this.autosaveTimer);

        this.autosaveTimer = setTimeout(() => {
            this.saveCurrentDraft();
        }, this.autosaveDelay);
    },

    /**
     * Save current form state as draft
     */
    saveCurrentDraft: function() {
        if (!this.isDirty) return;

        const section = App.currentSection;

        if (!section) return;

        const draftKey = this.getDraftKey();
        const formData = this.collectFormData();

        if (!formData || Object.keys(formData).length === 0) return;

        try {
            localStorage.setItem(draftKey, JSON.stringify({
                section: section,
                editingId: App.editingItem?.id || null,
                timestamp: Date.now(),
                data: formData
            }));

            this.lastSaveTime = Date.now();
            this.isDirty = false;
            this.showSaveIndicator();
        } catch (e) {
            console.error('Failed to save draft:', e);
        }
    },

    /**
     * Collect form data from the modal
     */
    collectFormData: function() {
        const data = {};

        $('#modal-body input, #modal-body textarea, #modal-body select').each((_, el) => {
            const $el = $(el);
            const name = $el.attr('id') || $el.data('field');

            if (!name) return;

            if ($el.attr('type') === 'checkbox') {
                data[name] = $el.is(':checked');
            } else {
                data[name] = $el.val();
            }
        });

        return data;
    },

    /**
     * Get draft storage key
     */
    getDraftKey: function() {
        const tenant = App.currentTenant || 'default';
        const section = App.currentSection || 'unknown';
        const itemId = App.editingItem?.id || 'new';

        return `pmp_draft_${tenant}_${section}_${itemId}`;
    },

    /**
     * Check if a draft exists for current context
     */
    hasDraft: function() {
        const key = this.getDraftKey();
        const stored = localStorage.getItem(key);

        if (!stored) return false;

        try {
            const draft = JSON.parse(stored);
            // Check if draft is less than 24 hours old
            return (Date.now() - draft.timestamp) < 24 * 60 * 60 * 1000;
        } catch (e) {
            return false;
        }
    },

    /**
     * Get stored draft
     */
    getDraft: function() {
        const key = this.getDraftKey();
        const stored = localStorage.getItem(key);

        if (!stored) return null;

        try {
            return JSON.parse(stored);
        } catch (e) {
            return null;
        }
    },

    /**
     * Restore draft to form
     */
    restoreDraft: function(draft) {
        if (!draft || !draft.data) return;

        Object.entries(draft.data).forEach(([key, value]) => {
            const $el = $(`#${key}, [data-field="${key}"]`);

            if ($el.length === 0) return;

            if ($el.attr('type') === 'checkbox') {
                $el.prop('checked', value);
            } else {
                $el.val(value);
            }

            // Trigger change event for dynamic updates
            $el.trigger('change');
        });

        App.showToast('Draft restored', 'success');
    },

    /**
     * Clear stored draft
     */
    clearDraft: function() {
        const key = this.getDraftKey();
        localStorage.removeItem(key);
        this.isDirty = false;
        this.hideIndicator();
    },

    /**
     * Clear all drafts for current tenant
     */
    clearAllDrafts: function() {
        const tenant = App.currentTenant || 'default';
        const prefix = `pmp_draft_${tenant}_`;

        Object.keys(localStorage)
            .filter(key => key.startsWith(prefix))
            .forEach(key => localStorage.removeItem(key));
    },

    /**
     * Show save indicator
     */
    showSaveIndicator: function() {
        $('#autosave-indicator').removeClass('hidden');

        // Hide after 3 seconds
        setTimeout(() => {
            this.hideIndicator();
        }, 3000);
    },

    /**
     * Hide save indicator
     */
    hideIndicator: function() {
        $('#autosave-indicator').addClass('hidden');
    },

    /**
     * Cancel any pending autosave
     */
    cancel: function() {
        clearTimeout(this.autosaveTimer);
        this.isDirty = false;
    },

    /**
     * Prompt to restore draft if one exists
     */
    promptRestoreDraft: function() {
        if (!this.hasDraft()) return false;

        const draft = this.getDraft();

        if (!draft) return false;

        const timeAgo = this.formatTimeAgo(draft.timestamp);
        const restore = confirm(`A draft from ${timeAgo} was found. Would you like to restore it?`);

        if (restore) {
            this.restoreDraft(draft);
            return true;
        } else {
            this.clearDraft();
            return false;
        }
    },

    /**
     * Format time ago string
     */
    formatTimeAgo: function(timestamp) {
        const diff = Date.now() - timestamp;
        const minutes = Math.floor(diff / (1000 * 60));
        const hours = Math.floor(diff / (1000 * 60 * 60));

        if (minutes < 1) return 'just now';
        if (minutes === 1) return '1 minute ago';
        if (minutes < 60) return `${minutes} minutes ago`;
        if (hours === 1) return '1 hour ago';
        return `${hours} hours ago`;
    }
};

// Initialize when document is ready
$(document).ready(() => Autosave.init());
