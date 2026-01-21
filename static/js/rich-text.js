/**
 * Rich Text Editor Component
 * Quill.js integration for entity schema forms
 */

const RichText = {
    editors: {},

    /**
     * Initialize a Quill editor for a field
     */
    initEditor: function(fieldName, initialValue) {
        const containerId = `quill-${fieldName}`;
        const container = document.getElementById(containerId);

        if (!container) {
            console.error(`Container ${containerId} not found`);
            return null;
        }

        // Destroy existing editor if any
        this.destroyEditor(fieldName);

        // Create Quill editor
        const editor = new Quill(`#${containerId}`, {
            theme: 'snow',
            placeholder: 'Enter content...',
            modules: {
                toolbar: [
                    [{ 'header': [1, 2, 3, false] }],
                    ['bold', 'italic', 'underline', 'strike'],
                    [{ 'list': 'ordered'}, { 'list': 'bullet' }],
                    [{ 'indent': '-1'}, { 'indent': '+1' }],
                    ['link', 'blockquote', 'code-block'],
                    [{ 'color': [] }, { 'background': [] }],
                    ['clean']
                ]
            }
        });

        // Set initial value
        if (initialValue) {
            if (typeof initialValue === 'string') {
                // Check if it's HTML or plain text
                if (initialValue.startsWith('<')) {
                    editor.clipboard.dangerouslyPasteHTML(initialValue);
                } else {
                    editor.setText(initialValue);
                }
            } else if (typeof initialValue === 'object') {
                // Assume it's a Delta
                editor.setContents(initialValue);
            }
        }

        // Store reference
        this.editors[fieldName] = editor;

        // Sync content to hidden input on change
        editor.on('text-change', () => {
            this.syncToHiddenField(fieldName);

            // Trigger autosave if available
            if (typeof Autosave !== 'undefined') {
                Autosave.scheduleAutosave();
            }
        });

        return editor;
    },

    /**
     * Destroy an editor instance
     */
    destroyEditor: function(fieldName) {
        if (this.editors[fieldName]) {
            delete this.editors[fieldName];
        }

        const containerId = `quill-${fieldName}`;
        const container = document.getElementById(containerId);

        if (container) {
            container.innerHTML = '';
        }
    },

    /**
     * Destroy all editors
     */
    destroyAll: function() {
        Object.keys(this.editors).forEach(fieldName => {
            this.destroyEditor(fieldName);
        });
        this.editors = {};
    },

    /**
     * Get HTML content from an editor
     */
    getHtml: function(fieldName) {
        const editor = this.editors[fieldName];

        if (!editor) return '';
        return editor.root.innerHTML;
    },

    /**
     * Get plain text content from an editor
     */
    getText: function(fieldName) {
        const editor = this.editors[fieldName];

        if (!editor) return '';
        return editor.getText();
    },

    /**
     * Get Delta content from an editor
     */
    getDelta: function(fieldName) {
        const editor = this.editors[fieldName];

        if (!editor) return null;
        return editor.getContents();
    },

    /**
     * Sync editor content to hidden field
     */
    syncToHiddenField: function(fieldName) {
        const hiddenField = document.querySelector(`[data-field="${fieldName}"][data-rich-text="true"]`);

        if (hiddenField) {
            hiddenField.value = this.getHtml(fieldName);
        }
    },

    /**
     * Render a rich text field widget
     */
    renderWidget: function(name, value, label, isRequired) {
        const requiredMark = isRequired ? ' *' : '';
        const valueStr = value || '';
        const escapedValue = this.escapeHtml(valueStr);

        return `
            <div class="rich-text-field">
                <label class="block text-sm font-medium text-gray-700 mb-1">${label}${requiredMark}</label>
                <input type="hidden" data-field="${name}" data-type="string" data-rich-text="true" value="${escapedValue}">
                <div id="quill-${name}" class="bg-white border rounded"></div>
            </div>
        `;
    },

    /**
     * Initialize all rich text editors in a container
     */
    initAllInContainer: function(container) {
        const $container = $(container);

        $container.find('[data-rich-text="true"]').each((_, input) => {
            const fieldName = $(input).data('field');
            const value = $(input).val();
            this.initEditor(fieldName, value);
        });
    },

    /**
     * Escape HTML special characters
     */
    escapeHtml: function(str) {
        if (typeof str !== 'string') str = String(str || '');
        return str
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
    }
};

// No auto-initialization needed - editors are created dynamically
