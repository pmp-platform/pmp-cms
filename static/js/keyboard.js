/**
 * Keyboard Shortcut Manager
 * Handles global keyboard shortcuts for the application
 */

const Keyboard = {
    // Track if we're inside an input/textarea
    isInputFocused: false,

    /**
     * Initialize keyboard shortcut listener
     */
    init: function() {
        this.bindEvents();
    },

    /**
     * Bind keyboard events
     */
    bindEvents: function() {
        // Track input focus
        $(document).on('focus', 'input, textarea, select, [contenteditable]', () => {
            this.isInputFocused = true;
        });

        $(document).on('blur', 'input, textarea, select, [contenteditable]', () => {
            this.isInputFocused = false;
        });

        // Global keydown handler
        $(document).on('keydown', (e) => this.handleKeydown(e));
    },

    /**
     * Handle keydown events
     */
    handleKeydown: function(e) {
        const key = e.key.toLowerCase();
        const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0;
        const ctrlOrCmd = isMac ? e.metaKey : e.ctrlKey;

        // Escape - Close any open modal
        if (key === 'escape') {
            e.preventDefault();
            this.closeModals();
            return;
        }

        // Ctrl/Cmd + K - Quick search
        if (ctrlOrCmd && key === 'k') {
            e.preventDefault();

            if (typeof QuickSearch !== 'undefined') {
                QuickSearch.open();
            }
            return;
        }

        // Don't process shortcuts when typing in inputs
        if (this.isInputFocused) {
            // Exception: Ctrl+S should work even in inputs
            if (ctrlOrCmd && key === 's') {
                e.preventDefault();
                this.saveForm();
            }
            return;
        }

        // Ctrl/Cmd + N - Create new
        if (ctrlOrCmd && key === 'n') {
            e.preventDefault();
            this.createNew();
            return;
        }

        // Ctrl/Cmd + S - Save form
        if (ctrlOrCmd && key === 's') {
            e.preventDefault();
            this.saveForm();
            return;
        }

        // Ctrl/Cmd + A - Select all (when in entities list)
        if (ctrlOrCmd && key === 'a') {
            if (App.currentSection === 'entities' && !$('#modal').hasClass('show')) {
                e.preventDefault();
                App.toggleSelectAllEntities(true);
                $('#select-all-entities').prop('checked', true);
            }
            return;
        }

        // ? - Show keyboard shortcuts help
        if (key === '?' || (e.shiftKey && key === '/')) {
            e.preventDefault();
            this.showHelp();
            return;
        }

        // / - Focus search (when not in input)
        if (key === '/' && !e.ctrlKey && !e.metaKey) {
            e.preventDefault();

            if (typeof QuickSearch !== 'undefined') {
                QuickSearch.open();
            }
            return;
        }
    },

    /**
     * Close all open modals
     */
    closeModals: function() {
        if ($('#quick-search-modal').hasClass('show')) {
            if (typeof QuickSearch !== 'undefined') {
                QuickSearch.close();
            }
            return;
        }

        if ($('#keyboard-help-modal').hasClass('show')) {
            this.hideHelp();
            return;
        }

        if ($('#bulk-delete-modal').hasClass('show')) {
            App.hideBulkDeleteModal();
            return;
        }

        if ($('#bulk-promote-modal').hasClass('show')) {
            App.hideBulkPromoteModal();
            return;
        }

        if ($('#bulk-schedule-modal').hasClass('show')) {
            App.hideBulkScheduleModal();
            return;
        }

        if ($('#modal').hasClass('show')) {
            App.hideModal();
            return;
        }

        if ($('#delete-modal').hasClass('show')) {
            App.hideDeleteModal();
            return;
        }
    },

    /**
     * Create new item
     */
    createNew: function() {
        if (!App.currentTenant || !App.currentSection) {
            return;
        }

        const nonCreatableSections = ['dashboard', 'storages', 'caches', 'calendar'];

        if (nonCreatableSections.includes(App.currentSection)) {
            return;
        }

        App.showCreateModal();
    },

    /**
     * Save form (trigger modal save)
     */
    saveForm: function() {
        if ($('#modal').hasClass('show') && $('#modal-save').is(':visible')) {
            App.saveItem();
        }
    },

    /**
     * Show keyboard shortcuts help modal
     */
    showHelp: function() {
        $('#keyboard-help-modal').addClass('show');
    },

    /**
     * Hide keyboard shortcuts help modal
     */
    hideHelp: function() {
        $('#keyboard-help-modal').removeClass('show');
    }
};

// Initialize when document is ready
$(document).ready(() => Keyboard.init());
