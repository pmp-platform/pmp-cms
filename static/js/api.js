/**
 * PMP-CMS API Client
 * jQuery-based AJAX utilities for API communication
 */

const API = {
    baseUrl: '/api/v1',
    authUrl: '/api/auth',

    /**
     * Get the stored auth token
     */
    getToken: function() {
        return localStorage.getItem('pmp_auth_token');
    },

    /**
     * Set the auth token
     */
    setToken: function(token) {
        localStorage.setItem('pmp_auth_token', token);
    },

    /**
     * Clear the auth token
     */
    clearToken: function() {
        localStorage.removeItem('pmp_auth_token');
        localStorage.removeItem('pmp_user');
    },

    /**
     * Get the stored user info
     */
    getUser: function() {
        const userStr = localStorage.getItem('pmp_user');
        return userStr ? JSON.parse(userStr) : null;
    },

    /**
     * Set the user info
     */
    setUser: function(user) {
        localStorage.setItem('pmp_user', JSON.stringify(user));
    },

    /**
     * Check if user is authenticated
     */
    isAuthenticated: function() {
        return !!this.getToken();
    },

    /**
     * Make an API request
     */
    request: function(method, endpoint, data, useAuth = true) {
        const headers = {
            'Content-Type': 'application/json'
        };

        if (useAuth) {
            const token = this.getToken();

            if (token) {
                headers['Authorization'] = `Bearer ${token}`;
            }
        }

        return new Promise((resolve, reject) => {
            $.ajax({
                url: this.baseUrl + endpoint,
                method: method,
                headers: headers,
                data: data ? JSON.stringify(data) : undefined,
                success: resolve,
                error: (xhr) => {
                    const error = xhr.responseJSON || { message: xhr.statusText };

                    // Handle 401 Unauthorized - redirect to login
                    if (xhr.status === 401) {
                        this.clearToken();
                        // Optionally trigger a login redirect event
                        $(document).trigger('auth:unauthorized');
                    }
                    reject(error);
                }
            });
        });
    },

    get: function(endpoint) {
        return this.request('GET', endpoint);
    },

    post: function(endpoint, data) {
        return this.request('POST', endpoint, data);
    },

    put: function(endpoint, data) {
        return this.request('PUT', endpoint, data);
    },

    delete: function(endpoint) {
        return this.request('DELETE', endpoint);
    },

    // Authentication
    auth: {
        login: function(tenant, email, password) {
            return new Promise((resolve, reject) => {
                $.ajax({
                    url: API.authUrl + '/login',
                    method: 'POST',
                    contentType: 'application/json',
                    data: JSON.stringify({ tenant, email, password }),
                    success: (response) => {
                        API.setToken(response.access_token);
                        API.setUser(response.user);
                        resolve(response);
                    },
                    error: (xhr) => {
                        const error = xhr.responseJSON || { message: xhr.statusText };
                        reject(error);
                    }
                });
            });
        },
        logout: function() {
            return new Promise((resolve) => {
                $.ajax({
                    url: API.authUrl + '/logout',
                    method: 'POST',
                    headers: {
                        'Authorization': `Bearer ${API.getToken()}`
                    },
                    complete: () => {
                        API.clearToken();
                        resolve();
                    }
                });
            });
        }
    },

    // Health check
    health: function() {
        return this.get('/health');
    },

    // Tenants
    tenants: {
        list: () => API.get('/tenants'),
        get: (id) => API.get(`/tenants/${id}`),
        create: (data) => API.post('/tenants', data),
        update: (id, data) => API.put(`/tenants/${id}`, data),
        delete: (id) => API.delete(`/tenants/${id}`)
    },

    // Categories (tenant-scoped)
    categories: {
        list: (tenant) => API.get(`/tenants/${tenant}/categories`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/categories/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/categories`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/categories/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/categories/${id}`),
        versions: (tenant, id) => API.get(`/tenants/${tenant}/categories/${id}/versions`),
        getVersion: (tenant, id, version) => API.get(`/tenants/${tenant}/categories/${id}/versions/${version}`),
        promote: (tenant, id, data) => API.post(`/tenants/${tenant}/categories/${id}/promote`, data),
        demote: (tenant, id, data) => API.post(`/tenants/${tenant}/categories/${id}/demote`, data)
    },

    // Entity Types (tenant-scoped)
    entityTypes: {
        list: (tenant) => API.get(`/tenants/${tenant}/entity-types`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/entity-types/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/entity-types`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/entity-types/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/entity-types/${id}`),
        versions: (tenant, id) => API.get(`/tenants/${tenant}/entity-types/${id}/versions`),
        getVersion: (tenant, id, version) => API.get(`/tenants/${tenant}/entity-types/${id}/versions/${version}`),
        promote: (tenant, id, data) => API.post(`/tenants/${tenant}/entity-types/${id}/promote`, data),
        demote: (tenant, id, data) => API.post(`/tenants/${tenant}/entity-types/${id}/demote`, data)
    },

    // Entities (tenant-scoped)
    entities: {
        list: (tenant, params) => {
            let endpoint = `/tenants/${tenant}/entities`;

            if (params) {
                const query = new URLSearchParams(params).toString();

                if (query) {
                    endpoint += '?' + query;
                }
            }
            return API.get(endpoint);
        },
        get: (tenant, id) => API.get(`/tenants/${tenant}/entities/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/entities`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/entities/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/entities/${id}`),
        versions: (tenant, id) => API.get(`/tenants/${tenant}/entities/${id}/versions`),
        getVersion: (tenant, id, version) => API.get(`/tenants/${tenant}/entities/${id}/versions/${version}`),
        promote: (tenant, id, data) => API.post(`/tenants/${tenant}/entities/${id}/promote`, data),
        demote: (tenant, id, data) => API.post(`/tenants/${tenant}/entities/${id}/demote`, data),
        // Schedule management
        setSchedule: (tenant, id, data) => API.put(`/tenants/${tenant}/entities/${id}/schedule`, data),
        clearSchedule: (tenant, id) => API.delete(`/tenants/${tenant}/entities/${id}/schedule`),
        listScheduled: (tenant, params) => {
            let endpoint = `/tenants/${tenant}/entities/scheduled`;

            if (params) {
                const query = new URLSearchParams(params).toString();

                if (query) {
                    endpoint += '?' + query;
                }
            }
            return API.get(endpoint);
        },
        listExpiring: (tenant, days) => {
            let endpoint = `/tenants/${tenant}/entities/expiring`;

            if (days) {
                endpoint += `?days=${days}`;
            }
            return API.get(endpoint);
        },
        bulkSchedule: (tenant, data) => API.post(`/tenants/${tenant}/entities/bulk-schedule`, data)
    },

    // Tags (tenant-scoped)
    tags: {
        list: (tenant) => API.get(`/tenants/${tenant}/tags`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/tags/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/tags`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/tags/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/tags/${id}`),
        autocomplete: (tenant, query, limit) => {
            let endpoint = `/tenants/${tenant}/tags/autocomplete?q=${encodeURIComponent(query)}`;

            if (limit) {
                endpoint += `&limit=${limit}`;
            }
            return API.get(endpoint);
        }
    },

    // Environments (tenant-scoped)
    environments: {
        list: (tenant) => API.get(`/tenants/${tenant}/environments`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/environments/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/environments`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/environments/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/environments/${id}`)
    },

    // Storages (global)
    storages: {
        list: () => API.get('/storages'),
        health: () => API.get('/storages/health'),
        get: (id) => API.get(`/storages/${id}`)
    },

    // Caches (global)
    caches: {
        list: () => API.get('/caches'),
        health: () => API.get('/caches/health'),
        stats: () => API.get('/caches/stats'),
        get: (id) => API.get(`/caches/${id}`),
        getStats: (id) => API.get(`/caches/${id}/stats`),
        clear: (data) => API.post('/caches/clear', data || {})
    },

    // Workflows (tenant-scoped)
    workflows: {
        list: (tenant) => API.get(`/tenants/${tenant}/workflows`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/workflows/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/workflows`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/workflows/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/workflows/${id}`),
        // Entity workflow operations
        getTransitions: (tenant, entityId) => API.get(`/tenants/${tenant}/entities/${entityId}/transitions`),
        transition: (tenant, entityId, data) => API.post(`/tenants/${tenant}/entities/${entityId}/transition`, data),
        getHistory: (tenant, entityId) => API.get(`/tenants/${tenant}/entities/${entityId}/workflow-history`)
    },

    // Users (tenant-scoped)
    users: {
        list: (tenant) => API.get(`/tenants/${tenant}/users`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/users/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/users`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/users/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/users/${id}`)
    },

    // Roles (tenant-scoped)
    roles: {
        list: (tenant) => API.get(`/tenants/${tenant}/roles`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/roles/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/roles`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/roles/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/roles/${id}`)
    },

    // User Groups (tenant-scoped)
    groups: {
        list: (tenant) => API.get(`/tenants/${tenant}/groups`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/groups/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/groups`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/groups/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/groups/${id}`)
    },

    // Entity Translations (tenant-scoped)
    entityTranslations: {
        list: (tenant, entityId) => API.get(`/tenants/${tenant}/entities/${entityId}/translations`),
        get: (tenant, entityId, locale) => API.get(`/tenants/${tenant}/entities/${entityId}/translations/${locale}`),
        upsert: (tenant, entityId, locale, data) => API.put(`/tenants/${tenant}/entities/${entityId}/translations/${locale}`, data),
        delete: (tenant, entityId, locale) => API.delete(`/tenants/${tenant}/entities/${entityId}/translations/${locale}`)
    },

    // Category Translations (tenant-scoped)
    categoryTranslations: {
        list: (tenant, categoryId) => API.get(`/tenants/${tenant}/categories/${categoryId}/translations`),
        get: (tenant, categoryId, locale) => API.get(`/tenants/${tenant}/categories/${categoryId}/translations/${locale}`),
        upsert: (tenant, categoryId, locale, data) => API.put(`/tenants/${tenant}/categories/${categoryId}/translations/${locale}`, data),
        delete: (tenant, categoryId, locale) => API.delete(`/tenants/${tenant}/categories/${categoryId}/translations/${locale}`)
    },

    // Bulk Translation Operations (tenant-scoped)
    translations: {
        export: (tenant, type) => {
            let endpoint = `/tenants/${tenant}/translations/export`;

            if (type && type !== 'all') {
                endpoint += `?type=${type}`;
            }
            return API.get(endpoint);
        },
        import: (tenant, data) => API.post(`/tenants/${tenant}/translations/import`, data)
    },

    // Attachment Types (tenant-scoped)
    attachmentTypes: {
        list: (tenant) => API.get(`/tenants/${tenant}/attachment-types`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/attachment-types/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/attachment-types`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/attachment-types/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/attachment-types/${id}`)
    },

    // Namespaces (tenant-scoped)
    namespaces: {
        list: (tenant) => API.get(`/tenants/${tenant}/namespaces`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/namespaces/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/namespaces`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/namespaces/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/namespaces/${id}`)
    },

    // Webhooks (tenant-scoped)
    webhooks: {
        list: (tenant) => API.get(`/tenants/${tenant}/webhooks`),
        get: (tenant, id) => API.get(`/tenants/${tenant}/webhooks/${id}`),
        create: (tenant, data) => API.post(`/tenants/${tenant}/webhooks`, data),
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/webhooks/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/webhooks/${id}`),
        test: (tenant, id) => API.post(`/tenants/${tenant}/webhooks/${id}/test`),
        regenerateSecret: (tenant, id) => API.post(`/tenants/${tenant}/webhooks/${id}/regenerate-secret`),
        deliveries: {
            list: (tenant, params) => {
                let endpoint = `/tenants/${tenant}/webhooks/deliveries`;

                if (params) {
                    const query = new URLSearchParams(params).toString();

                    if (query) {
                        endpoint += '?' + query;
                    }
                }
                return API.get(endpoint);
            },
            get: (tenant, id) => API.get(`/tenants/${tenant}/webhooks/deliveries/${id}`),
            retry: (tenant, id) => API.post(`/tenants/${tenant}/webhooks/deliveries/${id}/retry`)
        }
    },

    // Audit Logs (tenant-scoped)
    auditLogs: {
        list: (tenant, params) => {
            let endpoint = `/tenants/${tenant}/audit-logs`;

            if (params) {
                const query = new URLSearchParams(params).toString();

                if (query) {
                    endpoint += '?' + query;
                }
            }
            return API.get(endpoint);
        },
        get: (tenant, id) => API.get(`/tenants/${tenant}/audit-logs/${id}`)
    },

    // Attachments (tenant-scoped)
    attachments: {
        list: (tenant, params) => {
            let endpoint = `/tenants/${tenant}/attachments`;

            if (params) {
                const query = new URLSearchParams(params).toString();

                if (query) {
                    endpoint += '?' + query;
                }
            }
            return API.get(endpoint);
        },
        get: (tenant, id) => API.get(`/tenants/${tenant}/attachments/${id}`),
        upload: (tenant, attachmentTypeId, file) => {
            const formData = new FormData();
            formData.append('file', file);

            return new Promise((resolve, reject) => {
                $.ajax({
                    url: `${API.baseUrl}/tenants/${tenant}/attachments/upload/${attachmentTypeId}`,
                    method: 'POST',
                    headers: {
                        'Authorization': `Bearer ${API.getToken()}`
                    },
                    data: formData,
                    processData: false,
                    contentType: false,
                    success: resolve,
                    error: (xhr) => {
                        const error = xhr.responseJSON || { message: xhr.statusText };
                        reject(error);
                    }
                });
            });
        },
        update: (tenant, id, data) => API.put(`/tenants/${tenant}/attachments/${id}`, data),
        delete: (tenant, id) => API.delete(`/tenants/${tenant}/attachments/${id}`),
        downloadUrl: (tenant, id) => `${API.baseUrl}/tenants/${tenant}/attachments/${id}/download`
    }
};
