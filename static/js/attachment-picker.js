/**
 * Attachment Picker Component
 * Provides UI for selecting attachments in entity forms
 */

const AttachmentPicker = {
    // Cache for loaded attachments
    attachmentsCache: {},
    attachmentTypesCache: {},

    // Current picker state
    currentField: null,
    isMultiple: false,
    selectedIds: [],

    /**
     * Initialize the attachment picker modal
     */
    init: function() {
        this.createModal();
    },

    /**
     * Create the picker modal HTML
     */
    createModal: function() {
        if ($('#attachment-picker-modal').length > 0) return;

        const modalHtml = `
            <div id="attachment-picker-modal" class="fixed inset-0 bg-black bg-opacity-50 hidden z-50">
                <div class="flex items-center justify-center min-h-screen p-4">
                    <div class="bg-white rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] flex flex-col">
                        <div class="px-6 py-4 border-b flex justify-between items-center">
                            <h3 id="attachment-picker-title" class="text-lg font-semibold">Select Attachment</h3>
                            <button onclick="AttachmentPicker.close()" class="text-gray-500 hover:text-gray-700">&times;</button>
                        </div>
                        <div class="px-6 py-4 border-b">
                            <div class="flex gap-4 items-center">
                                <div class="flex-1">
                                    <input type="text" id="attachment-picker-search"
                                        class="w-full border rounded px-3 py-2"
                                        placeholder="Search attachments..."
                                        oninput="AttachmentPicker.debounceSearch()">
                                </div>
                                <div>
                                    <select id="attachment-picker-type-filter"
                                        class="border rounded px-3 py-2"
                                        onchange="AttachmentPicker.loadAttachments()">
                                        <option value="">All Types</option>
                                    </select>
                                </div>
                            </div>
                        </div>
                        <div id="attachment-picker-content" class="flex-1 overflow-y-auto p-6">
                            <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4" id="attachment-picker-grid">
                            </div>
                        </div>
                        <div class="px-6 py-4 border-t flex justify-between items-center">
                            <div id="attachment-picker-selection-count" class="text-sm text-gray-600">
                                0 selected
                            </div>
                            <div class="flex gap-2">
                                <button onclick="AttachmentPicker.close()"
                                    class="px-4 py-2 border rounded hover:bg-gray-50">
                                    Cancel
                                </button>
                                <button onclick="AttachmentPicker.confirm()"
                                    class="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700">
                                    Select
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;

        $('body').append(modalHtml);
    },

    /**
     * Open the picker for a specific field
     */
    open: function(fieldName, isMultiple, currentIds) {
        this.currentField = fieldName;
        this.isMultiple = isMultiple;
        this.selectedIds = Array.isArray(currentIds) ? [...currentIds] : (currentIds ? [currentIds] : []);

        const title = isMultiple ? 'Select Attachments' : 'Select Attachment';
        $('#attachment-picker-title').text(title);

        this.loadAttachmentTypes();
        this.loadAttachments();

        $('#attachment-picker-modal').removeClass('hidden');
    },

    /**
     * Close the picker
     */
    close: function() {
        $('#attachment-picker-modal').addClass('hidden');
        this.currentField = null;
        this.selectedIds = [];
    },

    /**
     * Confirm selection and update the field
     */
    confirm: function() {
        if (!this.currentField) return;

        const $field = $(`[data-attachment-field="${this.currentField}"]`);

        if (this.isMultiple) {
            $field.val(JSON.stringify(this.selectedIds));
        } else {
            $field.val(this.selectedIds[0] || '');
        }

        // Trigger change to update preview
        $field.trigger('change');
        this.close();
    },

    /**
     * Load attachment types for filter dropdown
     */
    loadAttachmentTypes: async function() {
        try {
            const tenant = App.currentTenant;
            const types = await API.attachmentTypes.list(tenant);
            const typesList = types.data || types;

            this.attachmentTypesCache = {};
            typesList.forEach(t => this.attachmentTypesCache[t.id] = t);

            const $select = $('#attachment-picker-type-filter');
            $select.html('<option value="">All Types</option>');

            typesList.forEach(type => {
                $select.append(`<option value="${type.id}">${type.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load attachment types:', e);
        }
    },

    /**
     * Load attachments with optional filtering
     */
    loadAttachments: async function() {
        try {
            const tenant = App.currentTenant;
            const params = {};
            const typeFilter = $('#attachment-picker-type-filter').val();

            if (typeFilter) {
                params.attachment_type_id = typeFilter;
            }

            const attachments = await API.attachments.list(tenant, params);
            const attachmentsList = attachments.data || attachments;

            this.attachmentsCache = {};
            attachmentsList.forEach(a => this.attachmentsCache[a.id] = a);

            this.renderAttachments(attachmentsList);
        } catch (e) {
            console.error('Failed to load attachments:', e);
            $('#attachment-picker-grid').html(
                '<p class="col-span-full text-center text-gray-500">Failed to load attachments</p>'
            );
        }
    },

    /**
     * Render attachments grid
     */
    renderAttachments: function(attachments) {
        const $grid = $('#attachment-picker-grid');
        const searchTerm = $('#attachment-picker-search').val().toLowerCase();

        // Filter by search term
        const filtered = attachments.filter(a => {
            if (!searchTerm) return true;
            return a.filename.toLowerCase().includes(searchTerm) ||
                   (a.external_id && a.external_id.toLowerCase().includes(searchTerm));
        });

        if (filtered.length === 0) {
            $grid.html('<p class="col-span-full text-center text-gray-500">No attachments found</p>');
            return;
        }

        $grid.html(filtered.map(attachment => this.renderAttachmentCard(attachment)).join(''));
        this.updateSelectionCount();
    },

    /**
     * Render a single attachment card
     */
    renderAttachmentCard: function(attachment) {
        const isSelected = this.selectedIds.includes(attachment.id);
        const selectedClass = isSelected ? 'ring-2 ring-blue-500 bg-blue-50' : 'hover:bg-gray-50';
        const checkIcon = isSelected ?
            '<div class="absolute top-2 right-2 w-6 h-6 bg-blue-500 text-white rounded-full flex items-center justify-center">&#10003;</div>' : '';

        const preview = this.getPreviewHtml(attachment);
        const typeName = this.attachmentTypesCache[attachment.attachment_type_id]?.name || 'Unknown';
        const sizeStr = this.formatFileSize(attachment.size);

        return `
            <div class="relative border rounded-lg p-3 cursor-pointer ${selectedClass}"
                onclick="AttachmentPicker.toggleSelection('${attachment.id}')">
                ${checkIcon}
                <div class="aspect-square mb-2 flex items-center justify-center bg-gray-100 rounded overflow-hidden">
                    ${preview}
                </div>
                <div class="truncate text-sm font-medium" title="${attachment.filename}">
                    ${attachment.filename}
                </div>
                <div class="text-xs text-gray-500">${typeName}</div>
                <div class="text-xs text-gray-400">${sizeStr}</div>
            </div>
        `;
    },

    /**
     * Get preview HTML for an attachment
     */
    getPreviewHtml: function(attachment) {
        const mimeType = attachment.mime_type || '';
        const downloadUrl = API.attachments.downloadUrl(App.currentTenant, attachment.id);

        if (mimeType.startsWith('image/')) {
            return `<img src="${downloadUrl}" alt="${attachment.filename}"
                class="max-w-full max-h-full object-contain">`;
        }

        // Icon based on mime type
        const icon = this.getMimeTypeIcon(mimeType);
        return `<div class="text-4xl text-gray-400">${icon}</div>`;
    },

    /**
     * Get icon for mime type
     */
    getMimeTypeIcon: function(mimeType) {
        if (mimeType.startsWith('image/')) return '&#128444;';
        if (mimeType.startsWith('video/')) return '&#127909;';
        if (mimeType.startsWith('audio/')) return '&#127925;';
        if (mimeType.includes('pdf')) return '&#128196;';
        if (mimeType.includes('word') || mimeType.includes('document')) return '&#128196;';
        if (mimeType.includes('sheet') || mimeType.includes('excel')) return '&#128200;';
        if (mimeType.includes('zip') || mimeType.includes('archive')) return '&#128230;';
        return '&#128196;';
    },

    /**
     * Format file size for display
     */
    formatFileSize: function(bytes) {
        if (!bytes) return '0 B';
        const units = ['B', 'KB', 'MB', 'GB'];
        let i = 0;

        while (bytes >= 1024 && i < units.length - 1) {
            bytes /= 1024;
            i++;
        }
        return `${bytes.toFixed(i > 0 ? 1 : 0)} ${units[i]}`;
    },

    /**
     * Toggle selection of an attachment
     */
    toggleSelection: function(attachmentId) {
        const index = this.selectedIds.indexOf(attachmentId);

        if (index > -1) {
            this.selectedIds.splice(index, 1);
        } else {
            if (this.isMultiple) {
                this.selectedIds.push(attachmentId);
            } else {
                this.selectedIds = [attachmentId];
            }
        }

        // Re-render to update selection state
        this.renderAttachments(Object.values(this.attachmentsCache));
    },

    /**
     * Update selection count display
     */
    updateSelectionCount: function() {
        const count = this.selectedIds.length;
        const text = count === 1 ? '1 selected' : `${count} selected`;
        $('#attachment-picker-selection-count').text(text);
    },

    /**
     * Debounced search
     */
    searchTimeout: null,
    debounceSearch: function() {
        clearTimeout(this.searchTimeout);
        this.searchTimeout = setTimeout(() => {
            this.renderAttachments(Object.values(this.attachmentsCache));
        }, 300);
    },

    /**
     * Render the attachment field widget for schema forms
     */
    renderWidget: function(fieldName, isMultiple, currentValue, label, isRequired) {
        const requiredMark = isRequired ? ' *' : '';
        const dataType = isMultiple ? 'array' : 'string';
        const valueStr = isMultiple ?
            JSON.stringify(currentValue || []) :
            (currentValue || '');

        const previewId = `attachment-preview-${fieldName}`;

        return `
            <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">${label}${requiredMark}</label>
                <div class="flex gap-2">
                    <input type="hidden"
                        data-field="${fieldName}"
                        data-type="${dataType}"
                        data-attachment-field="${fieldName}"
                        value="${this.escapeHtml(valueStr)}"
                        onchange="AttachmentPicker.updatePreview('${fieldName}', ${isMultiple})">
                    <button type="button"
                        class="px-4 py-2 border rounded hover:bg-gray-50 flex items-center gap-2"
                        onclick="AttachmentPicker.openFromField('${fieldName}', ${isMultiple})">
                        <span>&#128206;</span>
                        <span>${isMultiple ? 'Select Attachments' : 'Select Attachment'}</span>
                    </button>
                    <button type="button"
                        class="px-4 py-2 border rounded hover:bg-gray-50 text-red-600"
                        onclick="AttachmentPicker.clearField('${fieldName}', ${isMultiple})"
                        title="Clear selection">
                        &times;
                    </button>
                </div>
                <div id="${previewId}" class="mt-2 flex flex-wrap gap-2">
                    <!-- Preview will be rendered here -->
                </div>
            </div>
        `;
    },

    /**
     * Open picker from a field button
     */
    openFromField: function(fieldName, isMultiple) {
        const $field = $(`[data-attachment-field="${fieldName}"]`);
        let currentValue;

        if (isMultiple) {
            try {
                currentValue = JSON.parse($field.val() || '[]');
            } catch (e) {
                currentValue = [];
            }
        } else {
            currentValue = $field.val() || null;
        }

        this.open(fieldName, isMultiple, currentValue);
    },

    /**
     * Clear field value
     */
    clearField: function(fieldName, isMultiple) {
        const $field = $(`[data-attachment-field="${fieldName}"]`);
        $field.val(isMultiple ? '[]' : '');
        $field.trigger('change');
    },

    /**
     * Update preview for a field
     */
    updatePreview: async function(fieldName, isMultiple) {
        const $field = $(`[data-attachment-field="${fieldName}"]`);
        const $preview = $(`#attachment-preview-${fieldName}`);
        let ids;

        if (isMultiple) {
            try {
                ids = JSON.parse($field.val() || '[]');
            } catch (e) {
                ids = [];
            }
        } else {
            const val = $field.val();
            ids = val ? [val] : [];
        }

        if (ids.length === 0) {
            $preview.html('<span class="text-sm text-gray-500">No attachment selected</span>');
            return;
        }

        // Load attachment info if not cached
        const previews = await Promise.all(ids.map(async id => {
            try {
                if (!this.attachmentsCache[id]) {
                    const attachment = await API.attachments.get(App.currentTenant, id);
                    this.attachmentsCache[id] = attachment;
                }
                return this.renderPreviewChip(this.attachmentsCache[id]);
            } catch (e) {
                return `<span class="inline-flex items-center px-2 py-1 bg-red-100 text-red-800 rounded text-sm">${id.substring(0, 8)}... (not found)</span>`;
            }
        }));

        $preview.html(previews.join(''));
    },

    /**
     * Render a preview chip for an attachment
     */
    renderPreviewChip: function(attachment) {
        const downloadUrl = API.attachments.downloadUrl(App.currentTenant, attachment.id);
        const isImage = (attachment.mime_type || '').startsWith('image/');

        let content;

        if (isImage) {
            content = `<img src="${downloadUrl}" class="w-6 h-6 object-cover rounded">`;
        } else {
            content = `<span class="text-gray-500">${this.getMimeTypeIcon(attachment.mime_type)}</span>`;
        }

        return `
            <span class="inline-flex items-center gap-1 px-2 py-1 bg-gray-100 rounded text-sm">
                ${content}
                <span class="truncate max-w-[150px]">${attachment.filename}</span>
            </span>
        `;
    },

    /**
     * Escape HTML special characters
     */
    escapeHtml: function(str) {
        if (typeof str !== 'string') str = String(str);
        return str
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
    },

    /**
     * Initialize previews for existing values on page load
     */
    initializePreviews: function() {
        $('[data-attachment-field]').each((_, el) => {
            const fieldName = $(el).data('attachment-field');
            const dataType = $(el).data('type');
            const isMultiple = dataType === 'array';
            this.updatePreview(fieldName, isMultiple);
        });
    }
};

// Initialize when document is ready
$(document).ready(() => AttachmentPicker.init());
