/**
 * PMP-CMS Admin Application
 * Main application logic
 */

const App = {
    currentTenant: null,
    currentSection: null,
    editingItem: null,

    init: function() {
        this.bindEvents();
        this.checkAuthState();
        this.loadRecentItems();
    },

    bindEvents: function() {
        // Auth events
        $('#login-form').on('submit', (e) => this.handleLogin(e));
        $('#btn-logout').on('click', () => this.handleLogout());
        $(document).on('auth:unauthorized', () => this.showLoginScreen());

        // App events
        $('#tenant-select').on('change', () => this.onTenantChange());
        $('.nav-item').on('click', (e) => this.onNavClick(e));
        $('#btn-create').on('click', () => this.showCreateModal());
        $('#modal-close, #modal-cancel').on('click', () => this.hideModal());
        $('#modal-save').on('click', () => this.saveItem());
        $('#delete-cancel').on('click', () => this.hideDeleteModal());
        $('#delete-confirm').on('click', () => this.confirmDelete());
        $(window).on('hashchange', () => this.handleHashChange());
    },

    // ===== Authentication =====

    checkAuthState: function() {
        if (API.isAuthenticated()) {
            this.showAppScreen();
        } else {
            this.showLoginScreen();
        }
    },

    showLoginScreen: function() {
        $('#login-screen').removeClass('hidden');
        $('#app-container').addClass('hidden');
        $('#login-error').addClass('hidden');
        $('#login-form')[0].reset();
    },

    showAppScreen: function() {
        $('#login-screen').addClass('hidden');
        $('#app-container').removeClass('hidden');

        // Update user info display
        const user = API.getUser();

        if (user) {
            $('#user-name').text(user.name || 'User');
            $('#user-email').text(user.email || '');

            // Auto-select tenant if available
            if (user.tenant_external_id) {
                this.currentTenant = user.tenant_external_id;
            }
        }

        // Initialize app
        this.checkApiHealth();
        this.loadTenants();
        this.handleHashChange();
    },

    handleLogin: async function(e) {
        e.preventDefault();

        const tenant = $('#login-tenant').val().trim();
        const email = $('#login-email').val().trim();
        const password = $('#login-password').val();

        if (!tenant || !email || !password) {
            this.showLoginError('Please fill in all fields');
            return;
        }

        $('#login-btn').prop('disabled', true).text('Signing in...');
        $('#login-error').addClass('hidden');

        try {
            await API.auth.login(tenant, email, password);
            this.showAppScreen();
        } catch (error) {
            const message = error.message || 'Login failed. Please check your credentials.';
            this.showLoginError(message);
        } finally {
            $('#login-btn').prop('disabled', false).text('Sign In');
        }
    },

    showLoginError: function(message) {
        $('#login-error').text(message).removeClass('hidden');
    },

    handleLogout: async function() {
        try {
            await API.auth.logout();
        } catch (e) {
            console.error('Logout error:', e);
        }
        this.currentTenant = null;
        this.currentSection = null;
        this.showLoginScreen();
    },

    // ===== Navigation =====

    handleHashChange: function() {
        const hash = window.location.hash.substring(1);
        const globalSections = ['storages'];
        const tenantSections = ['dashboard', 'environments', 'namespaces', 'categories', 'entity-types', 'entities', 'tags', 'workflows', 'users', 'roles', 'groups', 'webhooks', 'attachment-types', 'attachments'];

        if (hash && [...globalSections, ...tenantSections].includes(hash)) {
            this.navigateToSection(hash);
        }
    },

    checkApiHealth: async function() {
        try {
            await API.health();
            $('#api-status').html('<span class="w-2 h-2 rounded-full bg-green-500 mr-2"></span>Connected');
        } catch (e) {
            $('#api-status').html('<span class="w-2 h-2 rounded-full bg-red-500 mr-2"></span>Disconnected');
        }
    },

    loadTenants: async function() {
        try {
            const response = await API.tenants.list();
            const tenants = response.data || response;
            const select = $('#tenant-select');
            select.find('option:not(:first)').remove();

            tenants.forEach(t => {
                select.append(`<option value="${t.external_id}">${t.name}</option>`);
            });

            // Auto-select user's tenant if available
            const user = API.getUser();

            if (user && user.tenant_external_id) {
                select.val(user.tenant_external_id);
                this.currentTenant = user.tenant_external_id;
            }
        } catch (e) {
            this.showToast('Failed to load tenants', 'error');
        }
    },

    onTenantChange: function() {
        this.currentTenant = $('#tenant-select').val() || null;
        this.environmentsCache = {}; // Clear cache on tenant change
        this.entityTypeCache = {}; // Clear entity type cache too

        if (this.currentSection) {
            this.loadSection(this.currentSection);
        } else {
            this.updateView();
        }
    },

    onNavClick: function(e) {
        e.preventDefault();
        const section = $(e.currentTarget).data('section');
        window.location.hash = section;
    },

    navigateToSection: function(section) {
        $('.nav-item').removeClass('active');
        $(`.nav-item[data-section="${section}"]`).addClass('active');
        this.currentSection = section;
        this.updateBreadcrumbs();
        this.loadSection(section);

        // Show quick search button when tenant is selected
        if (this.currentTenant) {
            $('#btn-quick-search').removeClass('hidden');
        }
    },

    updateView: function() {
        const hasTenant = !!this.currentTenant;
        const hasSection = !!this.currentSection;
        const isGlobalSection = this.currentSection === 'storages';
        const isDashboard = this.currentSection === 'dashboard';
        const isCalendar = this.currentSection === 'calendar';
        const isEntities = this.currentSection === 'entities';
        const isAttachments = this.currentSection === 'attachments';
        const canShow = hasSection && (hasTenant || isGlobalSection);
        const canCreate = canShow && !isDashboard && !isGlobalSection && !isCalendar;

        $('#welcome-message').toggle(!hasSection);
        $('#no-tenant-message').toggle(hasSection && !hasTenant && !isGlobalSection);
        $('#data-container').toggle(canShow && !isCalendar);
        $('#calendar-container').toggle(canShow && isCalendar);
        $('#btn-create').toggle(canCreate);
        $('#entity-filters').toggle(canShow && isEntities);
        $('#attachment-filters').toggle(canShow && isAttachments);
    },

    loadSection: function(section) {
        this.updateView();

        const globalSections = ['storages'];
        const isGlobalSection = globalSections.includes(section);

        if (!isGlobalSection && !this.currentTenant) return;

        const titles = {
            'dashboard': 'Dashboard',
            'environments': 'Environments',
            'namespaces': 'Namespaces',
            'categories': 'Categories',
            'entity-types': 'Entity Types',
            'entities': 'Entities',
            'calendar': 'Content Calendar',
            'tags': 'Tags',
            'workflows': 'Workflows',
            'users': 'Users',
            'roles': 'Roles',
            'groups': 'User Groups',
            'webhooks': 'Webhooks',
            'storages': 'Storage Backends',
            'attachment-types': 'Attachment Types',
            'attachments': 'Attachments'
        };

        $('#page-title').text(titles[section] || section);
        this.loadData(section);
    },

    loadData: async function(section) {
        const globalSections = ['storages'];
        const isGlobalSection = globalSections.includes(section);

        if (!isGlobalSection && !this.currentTenant) return;

        try {
            let response;
            let data;

            switch (section) {
                case 'storages':
                    await this.renderStorages();
                    return;
                case 'caches':
                    await this.renderCaches();
                    return;
                case 'dashboard':
                    await this.renderDashboard();
                    return;
                case 'calendar':
                    await this.renderCalendar();
                    return;
                case 'environments':
                    response = await API.environments.list(this.currentTenant);
                    data = response.data || response;
                    this.renderEnvironments(data);
                    break;
                case 'namespaces':
                    response = await API.namespaces.list(this.currentTenant);
                    data = response.data || response;
                    this.renderNamespaces(data);
                    break;
                case 'categories':
                    response = await API.categories.list(this.currentTenant);
                    data = response.data || response;
                    this.renderCategories(data);
                    break;
                case 'entity-types':
                    response = await API.entityTypes.list(this.currentTenant);
                    data = response.data || response;
                    this.renderEntityTypes(data);
                    break;
                case 'entities':
                    this.loadNamespacesForFilter();
                    response = await API.entities.list(this.currentTenant, this.getEntityFilterParams());
                    data = response.data || response;
                    this.renderEntities(data);
                    break;
                case 'tags':
                    response = await API.tags.list(this.currentTenant);
                    data = response.data || response;
                    this.renderTags(data);
                    break;
                case 'workflows':
                    response = await API.workflows.list(this.currentTenant);
                    data = response.data || response;
                    this.renderWorkflows(data);
                    break;
                case 'users':
                    response = await API.users.list(this.currentTenant);
                    data = response.data || response;
                    this.renderUsers(data);
                    break;
                case 'roles':
                    response = await API.roles.list(this.currentTenant);
                    data = response.data || response;
                    this.renderRoles(data);
                    break;
                case 'groups':
                    response = await API.groups.list(this.currentTenant);
                    data = response.data || response;
                    this.renderGroups(data);
                    break;
                case 'webhooks':
                    response = await API.webhooks.list(this.currentTenant);
                    data = response.data || response;
                    this.renderWebhooks(data);
                    break;
                case 'attachment-types':
                    response = await API.attachmentTypes.list(this.currentTenant);
                    data = response.data || response;
                    this.renderAttachmentTypes(data);
                    break;
                case 'attachments':
                    this.loadNamespacesForAttachmentFilter();
                    response = await API.attachments.list(this.currentTenant, this.getAttachmentFilterParams());
                    data = response.data || response;
                    this.renderAttachments(data);
                    break;
            }
        } catch (e) {
            this.showToast(`Failed to load ${section}: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    renderTableHeader: function(columns) {
        const header = columns.map(col =>
            `<th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">${col}</th>`
        ).join('');
        $('#table-header').html(header + '<th class="px-6 py-3 text-right">Actions</th>');
    },

    renderActions: function(id) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium">
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    renderDashboard: async function() {
        const container = $('#data-container');
        container.html('<div class="text-center py-8 text-gray-500">Loading dashboard...</div>');

        try {
            // Load all data in parallel
            const [envRes, catRes, typeRes, entRes, tagRes, scheduledRes, auditRes] = await Promise.all([
                API.environments.list(this.currentTenant),
                API.categories.list(this.currentTenant),
                API.entityTypes.list(this.currentTenant),
                API.entities.list(this.currentTenant, { include_scheduled: 'true', include_expired: 'true' }),
                API.tags.list(this.currentTenant),
                API.entities.listScheduled(this.currentTenant).catch(() => ({ data: [] })),
                API.auditLogs.list(this.currentTenant, { limit: 10 }).catch(() => ({ data: [] }))
            ]);

            const entities = entRes.data || entRes;
            const entityTypes = typeRes.data || typeRes;
            const scheduledEntities = (scheduledRes.data || scheduledRes).slice(0, 5);
            const auditLogs = (auditRes.data || auditRes).slice(0, 10);

            const stats = {
                environments: (envRes.data || envRes).length,
                categories: (catRes.data || catRes).length,
                entityTypes: entityTypes.length,
                entities: entities.length,
                tags: (tagRes.data || tagRes).length
            };

            const statCards = [
                { label: 'Environments', value: stats.environments, href: '#environments', color: 'blue' },
                { label: 'Categories', value: stats.categories, href: '#categories', color: 'green' },
                { label: 'Entity Types', value: stats.entityTypes, href: '#entity-types', color: 'purple' },
                { label: 'Entities', value: stats.entities, href: '#entities', color: 'orange' },
                { label: 'Tags', value: stats.tags, href: '#tags', color: 'pink' }
            ];

            const colorClasses = {
                blue: 'bg-blue-50 border-blue-200 text-blue-700',
                green: 'bg-green-50 border-green-200 text-green-700',
                purple: 'bg-purple-50 border-purple-200 text-purple-700',
                orange: 'bg-orange-50 border-orange-200 text-orange-700',
                pink: 'bg-pink-50 border-pink-200 text-pink-700'
            };

            const cardsHtml = statCards.map(card => `
                <a href="${card.href}" class="block p-6 bg-white rounded-lg shadow hover:shadow-md transition-shadow border-l-4 ${colorClasses[card.color]}">
                    <div class="text-3xl font-bold mb-1">${card.value}</div>
                    <div class="text-sm text-gray-600">${card.label}</div>
                </a>
            `).join('');

            // Scheduled content widget
            const scheduledHtml = scheduledEntities.length > 0 ? scheduledEntities.map(e => {
                const date = e.publish_at ? new Date(e.publish_at) : null;
                const dateStr = date ? date.toLocaleDateString() + ' ' + date.toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'}) : '-';
                return `
                    <li class="py-2 flex justify-between items-center">
                        <div>
                            <span class="font-medium">${e.external_id}</span>
                            <span class="text-xs text-gray-500 ml-2">${dateStr}</span>
                        </div>
                        <span class="text-xs px-2 py-1 rounded bg-blue-100 text-blue-800">Scheduled</span>
                    </li>
                `;
            }).join('') : '<li class="py-2 text-gray-500 text-sm">No scheduled content</li>';

            // Activity feed
            const activityHtml = auditLogs.length > 0 ? auditLogs.map(log => {
                const actionColors = {
                    create: 'text-green-600',
                    update: 'text-blue-600',
                    delete: 'text-red-600',
                    login: 'text-purple-600',
                    logout: 'text-gray-600'
                };
                const actionColor = actionColors[log.action] || 'text-gray-600';
                const timeAgo = this.formatRelativeTime(log.created_at);
                return `
                    <li class="py-2 flex items-start gap-2">
                        <span class="text-xs font-medium ${actionColor} uppercase w-16">${log.action}</span>
                        <div class="flex-1">
                            <span class="text-sm text-gray-700">${log.resource_type}</span>
                            <span class="text-xs text-gray-400 ml-2">${timeAgo}</span>
                        </div>
                    </li>
                `;
            }).join('') : '<li class="py-2 text-gray-500 text-sm">No recent activity</li>';

            container.html(`
                <div class="space-y-6">
                    <!-- Stat Cards -->
                    <div class="grid grid-cols-1 md:grid-cols-3 lg:grid-cols-5 gap-4">
                        ${cardsHtml}
                    </div>

                    <!-- Charts Row -->
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                        <div class="bg-white rounded-lg shadow p-6">
                            <div style="height: 200px;">
                                <canvas id="chart-status"></canvas>
                            </div>
                        </div>
                        <div class="bg-white rounded-lg shadow p-6">
                            <div style="height: 200px;">
                                <canvas id="chart-types"></canvas>
                            </div>
                        </div>
                        <div class="bg-white rounded-lg shadow p-6">
                            <div style="height: 200px;">
                                <canvas id="chart-schedule"></canvas>
                            </div>
                        </div>
                    </div>

                    <!-- Widgets Row -->
                    <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
                        <!-- Scheduled Content -->
                        <div class="bg-white rounded-lg shadow p-6">
                            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                                <span>&#128197;</span> Upcoming Publications
                            </h3>
                            <ul class="divide-y">${scheduledHtml}</ul>
                            <a href="#calendar" class="block mt-4 text-sm text-blue-600 hover:text-blue-800">View calendar &rarr;</a>
                        </div>

                        <!-- Activity Feed -->
                        <div class="bg-white rounded-lg shadow p-6">
                            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                                <span>&#128200;</span> Recent Activity
                            </h3>
                            <ul class="divide-y max-h-64 overflow-y-auto">${activityHtml}</ul>
                        </div>

                        <!-- Quick Actions -->
                        <div class="bg-white rounded-lg shadow p-6">
                            <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
                                <span>&#9889;</span> Quick Actions
                            </h3>
                            <div class="space-y-2">
                                <button onclick="window.location.hash='entities'; setTimeout(() => App.showCreateModal(), 100);"
                                    class="w-full text-left px-4 py-2 rounded hover:bg-gray-100 flex items-center gap-2">
                                    <span class="text-gray-400">+</span> Create Entity
                                </button>
                                <button onclick="window.location.hash='categories'; setTimeout(() => App.showCreateModal(), 100);"
                                    class="w-full text-left px-4 py-2 rounded hover:bg-gray-100 flex items-center gap-2">
                                    <span class="text-gray-400">+</span> Create Category
                                </button>
                                <button onclick="window.location.hash='attachments'; setTimeout(() => $('#upload-form').show(), 100);"
                                    class="w-full text-left px-4 py-2 rounded hover:bg-gray-100 flex items-center gap-2">
                                    <span class="text-gray-400">&#128206;</span> Upload Attachment
                                </button>
                                <button onclick="App.showScheduledEntities();"
                                    class="w-full text-left px-4 py-2 rounded hover:bg-gray-100 flex items-center gap-2">
                                    <span class="text-gray-400">&#128197;</span> View Scheduled
                                </button>
                                <button onclick="if(typeof QuickSearch !== 'undefined') QuickSearch.open();"
                                    class="w-full text-left px-4 py-2 rounded hover:bg-gray-100 flex items-center gap-2">
                                    <span class="text-gray-400">&#128269;</span> Quick Search <span class="kbd ml-auto">Ctrl+K</span>
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            `);

            // Initialize charts after DOM is rendered
            setTimeout(() => {
                if (typeof DashboardCharts !== 'undefined') {
                    DashboardCharts.createStatusChart('chart-status', entities);
                    DashboardCharts.createTypeChart('chart-types', entities, entityTypes);
                    DashboardCharts.createScheduleChart('chart-schedule', entities);
                }
            }, 100);
        } catch (e) {
            container.html(`<div class="text-center py-8 text-red-500">Failed to load dashboard: ${e.message || 'Unknown error'}</div>`);
        }
    },

    formatRelativeTime: function(dateStr) {
        if (!dateStr) return '';
        const date = new Date(dateStr);
        const now = new Date();
        const diff = now - date;
        const minutes = Math.floor(diff / (1000 * 60));
        const hours = Math.floor(diff / (1000 * 60 * 60));
        const days = Math.floor(diff / (1000 * 60 * 60 * 24));

        if (minutes < 1) return 'just now';
        if (minutes === 1) return '1 min ago';
        if (minutes < 60) return `${minutes} min ago`;
        if (hours === 1) return '1 hour ago';
        if (hours < 24) return `${hours} hours ago`;
        if (days === 1) return '1 day ago';
        return `${days} days ago`;
    },

    renderCalendar: async function() {
        Calendar.init(this.currentTenant);
        Calendar.render('#calendar-container');
    },

    renderStorages: async function() {
        const container = $('#data-container');
        container.html('<div class="text-center py-8 text-gray-500">Loading storage backends...</div>');

        try {
            const response = await API.storages.list();
            const storages = response.storages || [];
            const defaultStorage = response.default_storage;

            if (storages.length === 0) {
                container.html(`
                    <div class="bg-white rounded-lg shadow p-8 text-center">
                        <p class="text-gray-500">No storage backends configured.</p>
                    </div>
                `);
                return;
            }

            const storageCards = storages.map(storage => {
                const isDefault = storage.id === defaultStorage;
                const healthClass = storage.healthy ? 'bg-green-100 text-green-800' : 'bg-red-100 text-red-800';
                const healthText = storage.healthy ? 'Healthy' : 'Unhealthy';

                return `
                    <div class="bg-white rounded-lg shadow p-6">
                        <div class="flex justify-between items-start mb-4">
                            <div>
                                <h3 class="text-lg font-semibold">${storage.id}</h3>
                                ${isDefault ? '<span class="text-xs bg-blue-100 text-blue-800 px-2 py-1 rounded">Default</span>' : ''}
                            </div>
                            <span class="text-xs px-2 py-1 rounded ${healthClass}">${healthText}</span>
                        </div>
                        <div class="text-sm text-gray-600">
                            <div class="flex items-center gap-2">
                                <span class="font-medium">Type:</span>
                                <span class="px-2 py-1 bg-gray-100 rounded">${storage.storage_type}</span>
                            </div>
                        </div>
                    </div>
                `;
            }).join('');

            container.html(`
                <div class="space-y-4">
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                        ${storageCards}
                    </div>
                    <div class="bg-white rounded-lg shadow p-4">
                        <button onclick="App.refreshStorageHealth()" class="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600">
                            Refresh Health Status
                        </button>
                    </div>
                </div>
            `);
        } catch (e) {
            container.html(`<div class="text-center py-8 text-red-500">Failed to load storages: ${e.message || 'Unknown error'}</div>`);
        }
    },

    refreshStorageHealth: async function() {
        this.showToast('Refreshing storage health...', 'success');
        await this.renderStorages();
    },

    renderCaches: async function() {
        const container = $('#data-container');
        container.html('<div class="text-center py-8 text-gray-500">Loading cache backends...</div>');

        try {
            const [cacheResponse, statsResponse] = await Promise.all([
                API.caches.list(),
                API.caches.stats()
            ]);

            const caches = cacheResponse.caches || [];
            const defaultCache = cacheResponse.default_cache;
            const allStats = statsResponse.caches || [];

            if (caches.length === 0) {
                container.html(`
                    <div class="bg-white rounded-lg shadow p-8 text-center">
                        <p class="text-gray-500">No cache backends configured.</p>
                        <p class="text-sm text-gray-400 mt-2">Configure cache backends in your storage config file.</p>
                    </div>
                `);
                return;
            }

            const cacheCards = caches.map(cache => {
                const isDefault = cache.id === defaultCache;
                const healthClass = cache.healthy ? 'bg-green-100 text-green-800' : 'bg-red-100 text-red-800';
                const healthText = cache.healthy ? 'Healthy' : 'Unhealthy';
                const stats = allStats.find(s => s.id === cache.id) || {};

                return `
                    <div class="bg-white rounded-lg shadow p-6">
                        <div class="flex justify-between items-start mb-4">
                            <div>
                                <h3 class="text-lg font-semibold">${cache.id}</h3>
                                ${isDefault ? '<span class="text-xs bg-blue-100 text-blue-800 px-2 py-1 rounded">Default</span>' : ''}
                            </div>
                            <span class="text-xs px-2 py-1 rounded ${healthClass}">${healthText}</span>
                        </div>
                        <div class="text-sm text-gray-600 space-y-2">
                            <div class="flex items-center gap-2">
                                <span class="font-medium">Type:</span>
                                <span class="px-2 py-1 bg-gray-100 rounded">${cache.cache_type}</span>
                            </div>
                            <div class="grid grid-cols-2 gap-4 mt-4 pt-4 border-t">
                                <div>
                                    <div class="text-xs text-gray-500">Entries</div>
                                    <div class="text-lg font-semibold">${stats.entries || 0}</div>
                                </div>
                                <div>
                                    <div class="text-xs text-gray-500">Hit Rate</div>
                                    <div class="text-lg font-semibold">${stats.hit_rate ? (stats.hit_rate * 100).toFixed(1) + '%' : 'N/A'}</div>
                                </div>
                                <div>
                                    <div class="text-xs text-gray-500">Hits</div>
                                    <div class="text-lg font-semibold text-green-600">${stats.hits || 0}</div>
                                </div>
                                <div>
                                    <div class="text-xs text-gray-500">Misses</div>
                                    <div class="text-lg font-semibold text-red-600">${stats.misses || 0}</div>
                                </div>
                            </div>
                            ${stats.size_bytes ? `
                                <div class="text-xs text-gray-500 mt-2">
                                    Size: ${this.formatBytes(stats.size_bytes)}
                                </div>
                            ` : ''}
                        </div>
                        <div class="mt-4 pt-4 border-t">
                            <button onclick="App.clearSingleCache('${cache.id}')" class="text-sm px-3 py-1 border border-red-300 text-red-600 rounded hover:bg-red-50">
                                Clear Cache
                            </button>
                        </div>
                    </div>
                `;
            }).join('');

            container.html(`
                <div class="space-y-4">
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                        ${cacheCards}
                    </div>
                    <div class="bg-white rounded-lg shadow p-4 flex gap-2">
                        <button onclick="App.refreshCacheStats()" class="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600">
                            Refresh Stats
                        </button>
                        <button onclick="App.clearAllCaches()" class="px-4 py-2 border border-red-300 text-red-600 rounded hover:bg-red-50">
                            Clear All Caches
                        </button>
                    </div>
                </div>
            `);
        } catch (e) {
            container.html(`<div class="text-center py-8 text-red-500">Failed to load caches: ${e.message || 'Unknown error'}</div>`);
        }
    },

    refreshCacheStats: async function() {
        this.showToast('Refreshing cache stats...', 'success');
        await this.renderCaches();
    },

    clearSingleCache: async function(cacheId) {
        if (!confirm(`Are you sure you want to clear cache "${cacheId}"?`)) {
            return;
        }

        try {
            await API.caches.clear({ cache_id: cacheId });
            this.showToast(`Cache "${cacheId}" cleared successfully`, 'success');
            await this.renderCaches();
        } catch (e) {
            this.showToast(`Failed to clear cache: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    clearAllCaches: async function() {
        if (!confirm('Are you sure you want to clear ALL caches?')) {
            return;
        }

        try {
            await API.caches.clear({});
            this.showToast('All caches cleared successfully', 'success');
            await this.renderCaches();
        } catch (e) {
            this.showToast(`Failed to clear caches: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    formatBytes: function(bytes) {
        if (bytes === 0) return '0 B';
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    },

    renderEnvironments: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Description']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.description || '-'}</td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderCategories: async function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Version', 'Environments']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        // Load environments for badge display
        await this.loadEnvironmentsCache();

        data.forEach(item => {
            const envBadges = this.renderEnvironmentBadges(item.environment_ids || []);
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">v${item.version}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${envBadges}</td>
                    ${this.renderCategoryActions(item.id, item.version)}
                </tr>
            `);
        });
    },

    renderCategoryActions: function(id, version) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium whitespace-nowrap">
                <button class="text-indigo-600 hover:text-indigo-900 mr-3" onclick="App.showTranslationsModal('${id}', 'category')">Translate</button>
                <button class="text-green-600 hover:text-green-900 mr-3" onclick="App.showPromoteModal('${id}', ${version}, 'categories')">Promote</button>
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    renderEntityTypes: async function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Version', 'Has Schema', 'Environments']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        // Load environments for badge display
        await this.loadEnvironmentsCache();

        data.forEach(item => {
            const hasSchema = item.schema && Object.keys(item.schema).length > 0;
            const envBadges = this.renderEnvironmentBadges(item.environment_ids || []);
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">v${item.version}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${hasSchema ? 'Yes' : 'No'}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${envBadges}</td>
                    ${this.renderEntityTypeActions(item.id, item.version)}
                </tr>
            `);
        });
    },

    renderEntityTypeActions: function(id, version) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium whitespace-nowrap">
                <button class="text-green-600 hover:text-green-900 mr-3" onclick="App.showPromoteModal('${id}', ${version}, 'entity-types')">Promote</button>
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    selectedEntityIds: [],

    renderEntities: async function(data) {
        this.renderTableHeader(['', 'External ID', 'Entity Type', 'Status', 'Schedule', 'Version', 'Environments']);
        const tbody = $('#table-body');
        tbody.empty();

        // Clear selection and hide bulk actions
        this.selectedEntityIds = [];
        this.updateBulkActionsVisibility();

        // Add select all checkbox to header
        const headerRow = $('#table-header');
        headerRow.find('th:first').html(`
            <input type="checkbox" id="select-all-entities"
                class="w-4 h-4" onchange="App.toggleSelectAllEntities(this.checked)">
        `);

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        // Load environments for badge display
        await this.loadEnvironmentsCache();

        data.forEach(item => {
            const envBadges = this.renderEnvironmentBadges(item.environment_ids || []);
            const scheduleBadge = this.renderScheduleBadge(item);
            tbody.append(`
                <tr data-entity-id="${item.id}">
                    <td class="px-4 py-4 whitespace-nowrap">
                        <input type="checkbox" class="entity-checkbox w-4 h-4"
                            value="${item.id}" onchange="App.toggleEntitySelection('${item.id}')">
                    </td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.entity_type_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                        <span class="px-2 py-1 text-xs rounded ${this.getStatusClass(item.status)}">${item.status || 'draft'}</span>
                    </td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${scheduleBadge}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">v${item.version}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${envBadges}</td>
                    ${this.renderEntityActions(item.id, item.version)}
                </tr>
            `);
        });
    },

    toggleSelectAllEntities: function(checked) {
        const checkboxes = $('.entity-checkbox');
        this.selectedEntityIds = [];

        if (checked) {
            checkboxes.each((i, cb) => {
                cb.checked = true;
                this.selectedEntityIds.push($(cb).val());
            });
        } else {
            checkboxes.each((i, cb) => {
                cb.checked = false;
            });
        }

        this.updateBulkActionsVisibility();
    },

    toggleEntitySelection: function(entityId) {
        const idx = this.selectedEntityIds.indexOf(entityId);

        if (idx === -1) {
            this.selectedEntityIds.push(entityId);
        } else {
            this.selectedEntityIds.splice(idx, 1);
        }

        // Update select all checkbox state
        const totalCheckboxes = $('.entity-checkbox').length;
        $('#select-all-entities').prop('checked', this.selectedEntityIds.length === totalCheckboxes);
        this.updateBulkActionsVisibility();
    },

    updateBulkActionsVisibility: function() {
        const count = this.selectedEntityIds.length;

        if (count > 0) {
            $('#bulk-actions-bar').removeClass('hidden');
            $('#bulk-selection-count').text(`${count} selected`);
        } else {
            $('#bulk-actions-bar').addClass('hidden');
        }
    },

    clearEntitySelection: function() {
        this.selectedEntityIds = [];
        $('.entity-checkbox').prop('checked', false);
        $('#select-all-entities').prop('checked', false);
        this.updateBulkActionsVisibility();
    },

    showBulkScheduleModal: function() {
        const count = this.selectedEntityIds.length;

        if (count === 0) {
            this.showToast('No entities selected', 'error');
            return;
        }

        $('#bulk-schedule-info').text(`Set schedule for ${count} entities`);
        $('#bulk-publish-at').val('');
        $('#bulk-unpublish-at').val('');
        $('#bulk-schedule-error').addClass('hidden');
        $('#bulk-schedule-modal').addClass('show');
    },

    hideBulkScheduleModal: function() {
        $('#bulk-schedule-modal').removeClass('show');
    },

    applyBulkSchedule: async function() {
        const publishAt = $('#bulk-publish-at').val();
        const unpublishAt = $('#bulk-unpublish-at').val();

        // Validate
        if (!publishAt && !unpublishAt) {
            $('#bulk-schedule-error').text('Please set at least one date').removeClass('hidden');
            return;
        }

        if (publishAt && unpublishAt) {
            const pubDate = new Date(publishAt);
            const unpubDate = new Date(unpublishAt);

            if (unpubDate <= pubDate) {
                $('#bulk-schedule-error').text('Unpublish date must be after publish date').removeClass('hidden');
                return;
            }
        }

        try {
            const data = {
                entity_ids: this.selectedEntityIds,
                clear: false
            };

            if (publishAt) {
                data.publish_at = new Date(publishAt).toISOString();
            }

            if (unpublishAt) {
                data.unpublish_at = new Date(unpublishAt).toISOString();
            }

            const response = await API.entities.bulkSchedule(this.currentTenant, data);
            const result = response.data || response;
            this.hideBulkScheduleModal();
            this.clearEntitySelection();
            this.showToast(`Scheduled ${result.updated_count || this.selectedEntityIds.length} entities`, 'success');
            this.loadData('entities');
        } catch (e) {
            const msg = e.message || 'Failed to apply schedule';
            $('#bulk-schedule-error').text(msg).removeClass('hidden');
        }
    },

    bulkClearSchedule: async function() {
        if (this.selectedEntityIds.length === 0) {
            this.showToast('No entities selected', 'error');
            return;
        }

        if (!confirm(`Clear schedule from ${this.selectedEntityIds.length} entities?`)) {
            return;
        }

        try {
            const data = {
                entity_ids: this.selectedEntityIds,
                clear: true
            };

            const response = await API.entities.bulkSchedule(this.currentTenant, data);
            const result = response.data || response;
            this.clearEntitySelection();
            this.showToast(`Cleared schedule from ${result.updated_count || this.selectedEntityIds.length} entities`, 'success');
            this.loadData('entities');
        } catch (e) {
            this.showToast('Failed to clear schedules', 'error');
        }
    },

    // ===== Bulk Status Change =====

    applyBulkStatus: async function(status) {
        if (!status) return;

        if (this.selectedEntityIds.length === 0) {
            this.showToast('No entities selected', 'error');
            $('#bulk-status-select').val('');
            return;
        }

        const count = this.selectedEntityIds.length;

        if (!confirm(`Change status to "${status}" for ${count} entities?`)) {
            $('#bulk-status-select').val('');
            return;
        }

        try {
            let successCount = 0;
            let failCount = 0;

            for (const entityId of this.selectedEntityIds) {
                try {
                    const entity = await API.entities.get(this.currentTenant, entityId);
                    await API.entities.update(this.currentTenant, entityId, {
                        ...entity,
                        status: status
                    });
                    successCount++;
                } catch (e) {
                    failCount++;
                }
            }

            this.clearEntitySelection();
            $('#bulk-status-select').val('');

            if (failCount > 0) {
                this.showToast(`Updated ${successCount} entities, ${failCount} failed`, 'error');
            } else {
                this.showToast(`Updated ${successCount} entities to "${status}"`, 'success');
            }

            this.loadData('entities');
        } catch (e) {
            this.showToast('Failed to update status', 'error');
            $('#bulk-status-select').val('');
        }
    },

    // ===== Bulk Delete =====

    showBulkDeleteModal: function() {
        const count = this.selectedEntityIds.length;

        if (count === 0) {
            this.showToast('No entities selected', 'error');
            return;
        }

        $('#bulk-delete-message').text(`Are you sure you want to delete ${count} ${count === 1 ? 'item' : 'items'}?`);
        $('#bulk-delete-modal').addClass('show');
    },

    hideBulkDeleteModal: function() {
        $('#bulk-delete-modal').removeClass('show');
    },

    confirmBulkDelete: async function() {
        const count = this.selectedEntityIds.length;

        if (count === 0) {
            this.hideBulkDeleteModal();
            return;
        }

        try {
            let successCount = 0;
            let failCount = 0;

            for (const entityId of this.selectedEntityIds) {
                try {
                    await API.entities.delete(this.currentTenant, entityId);
                    successCount++;
                } catch (e) {
                    failCount++;
                }
            }

            this.hideBulkDeleteModal();
            this.clearEntitySelection();

            if (failCount > 0) {
                this.showToast(`Deleted ${successCount} entities, ${failCount} failed`, 'error');
            } else {
                this.showToast(`Deleted ${successCount} entities`, 'success');
            }

            this.loadData('entities');
        } catch (e) {
            this.showToast('Failed to delete entities', 'error');
        }
    },

    // ===== Bulk Promote =====

    showBulkPromoteModal: async function() {
        const count = this.selectedEntityIds.length;

        if (count === 0) {
            this.showToast('No entities selected', 'error');
            return;
        }

        try {
            await this.loadEnvironmentsCache();
            const allEnvs = Object.values(this.environmentsCache);

            if (allEnvs.length === 0) {
                this.showToast('No environments available. Create one first.', 'error');
                return;
            }

            const checkboxesHtml = allEnvs.map(env => `
                <label class="flex items-center gap-2 p-2 rounded hover:bg-gray-50 cursor-pointer">
                    <input type="checkbox" class="bulk-promote-env-checkbox" value="${env.id}">
                    <span>${env.name}</span>
                </label>
            `).join('');

            $('#bulk-promote-info').text(`Promote ${count} entities to selected environments`);
            $('#bulk-promote-environments').html(checkboxesHtml);
            $('#bulk-promote-error').addClass('hidden');
            $('#bulk-promote-modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load environments', 'error');
        }
    },

    hideBulkPromoteModal: function() {
        $('#bulk-promote-modal').removeClass('show');
    },

    confirmBulkPromote: async function() {
        const envIds = [];
        $('.bulk-promote-env-checkbox:checked').each((_, cb) => {
            envIds.push($(cb).val());
        });

        if (envIds.length === 0) {
            $('#bulk-promote-error').text('Please select at least one environment').removeClass('hidden');
            return;
        }

        try {
            let successCount = 0;
            let failCount = 0;

            for (const entityId of this.selectedEntityIds) {
                try {
                    const entity = await API.entities.get(this.currentTenant, entityId);

                    for (const envId of envIds) {
                        try {
                            await API.entities.promote(this.currentTenant, entityId, {
                                version: entity.version,
                                environment_id: envId
                            });
                        } catch (e) {
                            // Environment might already be assigned
                        }
                    }
                    successCount++;
                } catch (e) {
                    failCount++;
                }
            }

            this.hideBulkPromoteModal();
            this.clearEntitySelection();

            if (failCount > 0) {
                this.showToast(`Promoted ${successCount} entities, ${failCount} failed`, 'error');
            } else {
                this.showToast(`Promoted ${successCount} entities to selected environments`, 'success');
            }

            this.loadData('entities');
        } catch (e) {
            this.showToast('Failed to promote entities', 'error');
        }
    },

    // ===== Breadcrumb Navigation =====

    updateBreadcrumbs: function() {
        const $nav = $('#breadcrumb-nav');

        if (!this.currentSection || this.currentSection === 'dashboard') {
            $nav.addClass('hidden');
            return;
        }

        const titles = {
            'environments': 'Environments',
            'namespaces': 'Namespaces',
            'categories': 'Categories',
            'entity-types': 'Entity Types',
            'entities': 'Entities',
            'calendar': 'Calendar',
            'tags': 'Tags',
            'workflows': 'Workflows',
            'users': 'Users',
            'roles': 'Roles',
            'groups': 'User Groups',
            'webhooks': 'Webhooks',
            'storages': 'Storage Backends',
            'caches': 'Cache Backends',
            'attachment-types': 'Attachment Types',
            'attachments': 'Attachments'
        };

        const sectionTitle = titles[this.currentSection] || this.currentSection;
        let breadcrumbs = `
            <span class="breadcrumb-item cursor-pointer hover:text-blue-600" onclick="App.navigateToSection('dashboard')">Dashboard</span>
            <span class="breadcrumb-item text-gray-700">${sectionTitle}</span>
        `;

        $nav.html(breadcrumbs).removeClass('hidden');
    },

    // ===== Recent Items =====

    recentItems: [],

    addToRecentItems: function(item) {
        // Remove duplicates
        this.recentItems = this.recentItems.filter(r =>
            !(r.type === item.type && r.id === item.id)
        );

        // Add to front
        this.recentItems.unshift(item);

        // Keep only last 10
        this.recentItems = this.recentItems.slice(0, 10);

        // Save to localStorage
        try {
            localStorage.setItem('pmp_recent_items', JSON.stringify(this.recentItems));
        } catch (e) {
            console.error('Failed to save recent items:', e);
        }

        // Update sidebar
        this.renderRecentItemsSidebar();
    },

    loadRecentItems: function() {
        try {
            const stored = localStorage.getItem('pmp_recent_items');

            if (stored) {
                this.recentItems = JSON.parse(stored);
                this.renderRecentItemsSidebar();
            }
        } catch (e) {
            this.recentItems = [];
        }
    },

    renderRecentItemsSidebar: function() {
        const $sidebar = $('#recent-items-sidebar');
        const $list = $('#recent-items-list');

        if (this.recentItems.length === 0) {
            $sidebar.addClass('hidden');
            return;
        }

        $sidebar.removeClass('hidden');

        const icons = {
            'entities': '&#128196;',
            'categories': '&#128193;',
            'tags': '&#127991;',
            'entity-types': '&#128220;',
            'users': '&#128100;',
            'workflows': '&#128257;',
            'attachments': '&#128206;',
            'environments': '&#127760;'
        };

        const html = this.recentItems.slice(0, 5).map((item, index) => {
            const icon = icons[item.type] || '&#128196;';
            return `
                <li class="recent-item px-2 py-1 rounded cursor-pointer text-sm text-gray-600 flex items-center gap-2"
                    onclick="App.navigateToRecentItem(${index})">
                    <span class="text-gray-400">${icon}</span>
                    <span class="truncate flex-1">${this.escapeHtml(item.title)}</span>
                </li>
            `;
        }).join('');

        $list.html(html);
    },

    navigateToRecentItem: function(index) {
        const item = this.recentItems[index];

        if (!item) return;

        window.location.hash = item.type;
        setTimeout(() => this.editItem(item.id), 100);
    },

    escapeHtml: function(str) {
        if (!str) return '';
        return String(str)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
    },

    renderEntityActions: function(id, version) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium whitespace-nowrap">
                <button class="text-indigo-600 hover:text-indigo-900 mr-3" onclick="App.showTranslationsModal('${id}', 'entity')">Translate</button>
                <button class="text-orange-600 hover:text-orange-900 mr-3" onclick="App.showWorkflowTransitionModal('${id}')">Workflow</button>
                <button class="text-green-600 hover:text-green-900 mr-3" onclick="App.showPromoteModal('${id}', ${version}, 'entities')">Promote</button>
                ${version > 1 ? `<button class="text-purple-600 hover:text-purple-900 mr-3" onclick="App.showVersionComparison('${id}')">Compare</button>` : ''}
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    // Environment cache for displaying names
    environmentsCache: {},

    loadEnvironmentsCache: async function() {
        if (Object.keys(this.environmentsCache).length > 0) return;

        try {
            const response = await API.environments.list(this.currentTenant);
            const envs = response.data || response;
            envs.forEach(env => {
                this.environmentsCache[env.id] = env;
            });
        } catch (e) {
            console.error('Failed to load environments:', e);
        }
    },

    renderEnvironmentBadges: function(environmentIds) {
        if (!environmentIds || environmentIds.length === 0) {
            return '<span class="text-gray-400 text-xs">None</span>';
        }

        return environmentIds.map(id => {
            const env = this.environmentsCache[id];
            const name = env ? env.name : id.substring(0, 8);
            return `<span class="inline-block px-2 py-1 text-xs rounded bg-blue-100 text-blue-800 mr-1">${name}</span>`;
        }).join('');
    },

    getStatusClass: function(status) {
        const classes = {
            'draft': 'bg-gray-100 text-gray-800',
            'published': 'bg-green-100 text-green-800',
            'archived': 'bg-yellow-100 text-yellow-800'
        };
        return classes[status] || classes['draft'];
    },

    renderScheduleBadge: function(item) {
        const scheduledStatus = item.scheduled_status;

        if (!scheduledStatus || scheduledStatus === 'none') {
            return '<span class="text-gray-400 text-xs">-</span>';
        }

        const now = new Date();
        let badge = '';
        let timeInfo = '';

        switch (scheduledStatus) {
            case 'scheduled':
                if (item.publish_at) {
                    const pubDate = new Date(item.publish_at);
                    timeInfo = this.formatTimeUntil(pubDate, now);
                }
                badge = `<span class="px-2 py-1 text-xs rounded bg-blue-100 text-blue-800" title="Publishes ${item.publish_at}">Scheduled</span>`;

                if (timeInfo) {
                    badge += `<span class="ml-1 text-xs text-gray-500">${timeInfo}</span>`;
                }
                break;

            case 'published':
                if (item.unpublish_at) {
                    const unpubDate = new Date(item.unpublish_at);
                    timeInfo = this.formatTimeUntil(unpubDate, now);
                    badge = `<span class="px-2 py-1 text-xs rounded bg-green-100 text-green-800" title="Unpublishes ${item.unpublish_at}">Active</span>`;
                    badge += `<span class="ml-1 text-xs text-orange-600">${timeInfo}</span>`;
                } else {
                    badge = '<span class="px-2 py-1 text-xs rounded bg-green-100 text-green-800">Active</span>';
                }
                break;

            case 'expired':
                badge = `<span class="px-2 py-1 text-xs rounded bg-red-100 text-red-800" title="Expired ${item.unpublish_at}">Expired</span>`;
                break;

            default:
                return '<span class="text-gray-400 text-xs">-</span>';
        }

        return badge;
    },

    formatTimeUntil: function(targetDate, now) {
        const diff = targetDate - now;
        const absDiff = Math.abs(diff);

        const minutes = Math.floor(absDiff / (1000 * 60));
        const hours = Math.floor(absDiff / (1000 * 60 * 60));
        const days = Math.floor(absDiff / (1000 * 60 * 60 * 24));

        let timeStr = '';

        if (days > 0) {
            timeStr = `${days}d`;
        } else if (hours > 0) {
            timeStr = `${hours}h`;
        } else {
            timeStr = `${minutes}m`;
        }

        return diff > 0 ? `in ${timeStr}` : `${timeStr} ago`;
    },

    getEntityFilterParams: function() {
        const params = {};
        const namespace = $('#filter-namespace').val();
        const scheduledStatus = $('#filter-scheduled-status').val();
        const status = $('#filter-status').val();
        const includeExpired = $('#filter-include-expired').is(':checked');

        if (namespace) {
            params.namespace = namespace;
        }

        if (scheduledStatus) {
            params.scheduled_status = scheduledStatus;
        }

        if (status) {
            params.status = status;
        }

        if (includeExpired) {
            params.include_expired = 'true';
        }

        return Object.keys(params).length > 0 ? params : null;
    },

    applyEntityFilters: function() {
        if (this.currentSection === 'entities') {
            this.loadData('entities');
        }
    },

    loadNamespacesForFilter: async function() {
        if (!this.currentTenant) return;

        try {
            const response = await API.namespaces.list(this.currentTenant);
            const namespaces = response.data || response;
            const select = $('#filter-namespace');
            select.find('option:not(:first)').remove();

            namespaces.forEach(ns => {
                select.append(`<option value="${ns.external_id}">${ns.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load namespaces for filter:', e);
        }
    },

    loadNamespacesForAttachmentFilter: async function() {
        if (!this.currentTenant) return;

        try {
            const response = await API.namespaces.list(this.currentTenant);
            const namespaces = response.data || response;
            const select = $('#attachment-filter-namespace');
            select.find('option:not(:first)').remove();

            namespaces.forEach(ns => {
                select.append(`<option value="${ns.external_id}">${ns.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load namespaces for attachment filter:', e);
        }
    },

    getAttachmentFilterParams: function() {
        const params = {};
        const namespace = $('#attachment-filter-namespace').val();

        if (namespace) {
            params.namespace = namespace;
        }

        return Object.keys(params).length > 0 ? params : null;
    },

    applyAttachmentFilters: function() {
        if (this.currentSection === 'attachments') {
            this.loadData('attachments');
        }
    },

    clearAttachmentFilters: function() {
        $('#attachment-filter-namespace').val('');
        this.applyAttachmentFilters();
    },

    clearEntityFilters: function() {
        $('#filter-namespace').val('');
        $('#filter-scheduled-status').val('');
        $('#filter-status').val('');
        $('#filter-include-expired').prop('checked', false);
        this.applyEntityFilters();
    },

    showScheduledEntities: async function() {
        if (!this.currentTenant) return;

        try {
            const response = await API.entities.listScheduled(this.currentTenant);
            const data = response.data || response;
            $('#filter-scheduled-status').val('scheduled');
            this.renderEntities(data);
            this.showToast(`Found ${data.length} scheduled entities`, 'success');
        } catch (e) {
            this.showToast('Failed to load scheduled entities', 'error');
        }
    },

    showExpiringEntities: async function() {
        if (!this.currentTenant) return;

        try {
            const response = await API.entities.listExpiring(this.currentTenant, 7);
            const data = response.data || response;
            this.renderEntities(data);
            this.showToast(`Found ${data.length} entities expiring within 7 days`, 'success');
        } catch (e) {
            this.showToast('Failed to load expiring entities', 'error');
        }
    },

    renderTags: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Slug']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.slug || '-'}</td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderWorkflows: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Entity Type', 'Steps', 'Transitions']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const stepsCount = item.steps?.length || 0;
            const transitionsCount = item.transitions?.length || 0;
            const entityTypeId = item.entity_type_id ? item.entity_type_id.substring(0, 8) + '...' : 'Any';

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${entityTypeId}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                        <span class="px-2 py-1 bg-blue-100 text-blue-800 rounded text-xs">${stepsCount} steps</span>
                    </td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
                        <span class="px-2 py-1 bg-purple-100 text-purple-800 rounded text-xs">${transitionsCount} transitions</span>
                    </td>
                    ${this.renderWorkflowActions(item.id)}
                </tr>
            `);
        });
    },

    renderWorkflowActions: function(id) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium whitespace-nowrap">
                <button class="text-indigo-600 hover:text-indigo-900 mr-3" onclick="App.viewWorkflow('${id}')">View</button>
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    renderUsers: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Email', 'Active']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const activeClass = item.is_active ? 'bg-green-100 text-green-800' : 'bg-gray-100 text-gray-800';
            const activeText = item.is_active ? 'Active' : 'Inactive';

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.email}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm">
                        <span class="px-2 py-1 text-xs rounded ${activeClass}">${activeText}</span>
                    </td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderRoles: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Description', 'Permissions']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const permCount = item.permissions ? Object.keys(item.permissions).length : 0;

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.description || '-'}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm">
                        <span class="px-2 py-1 text-xs rounded bg-purple-100 text-purple-800">${permCount} resources</span>
                    </td>
                    ${this.renderRoleActions(item.id)}
                </tr>
            `);
        });
    },

    renderRoleActions: function(id) {
        return `
            <td class="px-6 py-4 text-right text-sm font-medium whitespace-nowrap">
                <button class="text-indigo-600 hover:text-indigo-900 mr-3" onclick="App.viewRolePermissions('${id}')">Permissions</button>
                <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${id}')">Edit</button>
                <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${id}')">Delete</button>
            </td>
        `;
    },

    viewRolePermissions: async function(roleId) {
        try {
            const role = await API.roles.get(this.currentTenant, roleId);
            const permissions = role.permissions || {};

            const resourceLabels = {
                'tenants': 'Tenants',
                'environments': 'Environments',
                'users': 'Users',
                'roles': 'Roles',
                'user_groups': 'User Groups',
                'categories': 'Categories',
                'tags': 'Tags',
                'entity_types': 'Entity Types',
                'entities': 'Entities',
                'workflows': 'Workflows'
            };

            const permHtml = Object.entries(permissions).map(([resource, perms]) => {
                const permBadges = perms.map(p =>
                    `<span class="px-2 py-1 text-xs rounded bg-blue-100 text-blue-800 mr-1">${p}</span>`
                ).join('');

                return `
                    <div class="p-3 bg-gray-50 rounded">
                        <div class="font-medium text-gray-800 mb-2">${resourceLabels[resource] || resource}</div>
                        <div>${permBadges || '<span class="text-gray-500 text-sm">No permissions</span>'}</div>
                    </div>
                `;
            }).join('');

            const modalHtml = `
                <div class="space-y-4">
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Role: ${role.name}</h4>
                        ${role.description ? `<p class="text-sm text-gray-600">${role.description}</p>` : ''}
                    </div>
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Permissions by Resource</h4>
                        <div class="space-y-2 max-h-80 overflow-auto">
                            ${permHtml || '<p class="text-gray-500 text-sm">No permissions configured</p>'}
                        </div>
                    </div>
                </div>
            `;

            this.editingItem = { id: roleId };
            $('#modal-title').text('Role Permissions');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load role: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    renderGroups: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Description', 'Roles']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const roleCount = item.role_ids ? item.role_ids.length : 0;

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.description || '-'}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm">
                        <span class="px-2 py-1 text-xs rounded bg-indigo-100 text-indigo-800">${roleCount} roles</span>
                    </td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderAttachmentTypes: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'MIME Types', 'Max Size']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const mimeTypes = item.allowed_mime_types && item.allowed_mime_types.length > 0
                ? item.allowed_mime_types.slice(0, 3).join(', ') + (item.allowed_mime_types.length > 3 ? '...' : '')
                : 'Any';

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${mimeTypes}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.max_file_size_display || 'Unlimited'}</td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderAttachments: function(data) {
        this.renderTableHeader(['Filename', 'Type', 'MIME', 'Size', 'Download']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.filename}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.mime_type}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.size_display}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm">
                        <a href="${item.download_url}" target="_blank" class="text-blue-600 hover:text-blue-900">Download</a>
                    </td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    viewWorkflow: async function(workflowId) {
        try {
            const workflow = await API.workflows.get(this.currentTenant, workflowId);
            const steps = workflow.steps || [];
            const transitions = workflow.transitions || [];

            // Build step map for lookups
            const stepMap = {};
            steps.forEach(s => { stepMap[s.id] = s; });

            const stepsHtml = steps.map(step => {
                const badges = [];
                if (step.is_initial) badges.push('<span class="px-1 py-0.5 bg-green-100 text-green-800 rounded text-xs">Initial</span>');
                if (step.is_final) badges.push('<span class="px-1 py-0.5 bg-red-100 text-red-800 rounded text-xs">Final</span>');

                return `
                    <div class="flex justify-between items-center p-3 bg-gray-50 rounded">
                        <div>
                            <span class="font-medium">${step.name}</span>
                            <span class="text-gray-500 text-sm ml-2">(${step.status})</span>
                        </div>
                        <div class="flex gap-1">${badges.join('')}</div>
                    </div>
                `;
            }).join('');

            const transitionsHtml = transitions.map(t => {
                const fromStep = stepMap[t.from_step_id];
                const toStep = stepMap[t.to_step_id];
                const fromName = fromStep?.name || 'Unknown';
                const toName = toStep?.name || 'Unknown';

                return `
                    <div class="flex items-center gap-2 p-3 bg-gray-50 rounded">
                        <span class="px-2 py-1 bg-blue-100 text-blue-800 rounded text-sm">${fromName}</span>
                        <span class="text-gray-400">→</span>
                        <span class="px-2 py-1 bg-green-100 text-green-800 rounded text-sm">${toName}</span>
                        <span class="text-gray-500 text-sm ml-auto">${t.name}</span>
                    </div>
                `;
            }).join('');

            const modalHtml = `
                <div class="space-y-4">
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Workflow Details</h4>
                        <div class="text-sm text-gray-600">
                            <p><strong>Name:</strong> ${workflow.name}</p>
                            <p><strong>External ID:</strong> ${workflow.external_id}</p>
                            ${workflow.description ? `<p><strong>Description:</strong> ${workflow.description}</p>` : ''}
                        </div>
                    </div>
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Steps (${steps.length})</h4>
                        <div class="space-y-2 max-h-40 overflow-auto">
                            ${stepsHtml || '<p class="text-gray-500 text-sm">No steps defined</p>'}
                        </div>
                    </div>
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Transitions (${transitions.length})</h4>
                        <div class="space-y-2 max-h-40 overflow-auto">
                            ${transitionsHtml || '<p class="text-gray-500 text-sm">No transitions defined</p>'}
                        </div>
                    </div>
                </div>
            `;

            this.editingItem = { id: workflowId };
            $('#modal-title').text('Workflow Details');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load workflow: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    showCreateModal: function() {
        this.editingItem = null;
        $('#modal-title').text(`Create ${this.getSectionTitle()}`);
        this.renderModalForm();
        this.showModal();
    },

    editItem: async function(id) {
        try {
            let item;

            switch (this.currentSection) {
                case 'environments':
                    item = await API.environments.get(this.currentTenant, id);
                    break;
                case 'categories':
                    item = await API.categories.get(this.currentTenant, id);
                    break;
                case 'entity-types':
                    item = await API.entityTypes.get(this.currentTenant, id);
                    break;
                case 'entities':
                    item = await API.entities.get(this.currentTenant, id);
                    break;
                case 'tags':
                    item = await API.tags.get(this.currentTenant, id);
                    break;
                case 'workflows':
                    item = await API.workflows.get(this.currentTenant, id);
                    break;
                case 'users':
                    item = await API.users.get(this.currentTenant, id);
                    break;
                case 'roles':
                    item = await API.roles.get(this.currentTenant, id);
                    break;
                case 'groups':
                    item = await API.groups.get(this.currentTenant, id);
                    break;
                case 'attachment-types':
                    item = await API.attachmentTypes.get(this.currentTenant, id);
                    break;
                case 'attachments':
                    item = await API.attachments.get(this.currentTenant, id);
                    break;
            }

            this.editingItem = item;
            $('#modal-title').text(`Edit ${this.getSectionTitle()}`);
            this.renderModalForm(item);
            this.showModal();

            // Track recently viewed/edited item
            this.addToRecentItems({
                type: this.currentSection,
                id: item.id,
                title: item.external_id || item.name || item.email || item.filename || 'Item',
                subtitle: this.getSectionTitle()
            });

            // Check for autosave draft
            if (typeof Autosave !== 'undefined') {
                setTimeout(() => Autosave.promptRestoreDraft(), 200);
            }
        } catch (e) {
            this.showToast('Failed to load item', 'error');
        }
    },

    deleteItem: function(id) {
        this.editingItem = { id };
        $('#delete-message').text(`Are you sure you want to delete this ${this.getSectionTitle().toLowerCase()}?`);
        this.showDeleteModal();
    },

    confirmDelete: async function() {
        if (!this.editingItem) return;

        try {
            switch (this.currentSection) {
                case 'environments':
                    await API.environments.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'categories':
                    await API.categories.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'entity-types':
                    await API.entityTypes.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'entities':
                    await API.entities.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'tags':
                    await API.tags.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'workflows':
                    await API.workflows.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'users':
                    await API.users.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'roles':
                    await API.roles.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'groups':
                    await API.groups.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'namespaces':
                    await API.namespaces.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'webhooks':
                    await API.webhooks.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'attachment-types':
                    await API.attachmentTypes.delete(this.currentTenant, this.editingItem.id);
                    break;
                case 'attachments':
                    await API.attachments.delete(this.currentTenant, this.editingItem.id);
                    break;
            }

            this.hideDeleteModal();
            this.showToast('Item deleted successfully', 'success');
            this.loadData(this.currentSection);
        } catch (e) {
            this.showToast(`Failed to delete: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    getSectionTitle: function() {
        const titles = {
            'environments': 'Environment',
            'namespaces': 'Namespace',
            'categories': 'Category',
            'entity-types': 'Entity Type',
            'entities': 'Entity',
            'tags': 'Tag',
            'workflows': 'Workflow',
            'users': 'User',
            'roles': 'Role',
            'groups': 'User Group',
            'webhooks': 'Webhook',
            'attachment-types': 'Attachment Type',
            'attachments': 'Attachment'
        };
        return titles[this.currentSection] || 'Item';
    },

    renderModalForm: function(item) {
        let html = '';

        switch (this.currentSection) {
            case 'environments':
                html = this.renderEnvironmentForm(item);
                break;
            case 'categories':
                html = this.renderCategoryForm(item);
                break;
            case 'entity-types':
                html = this.renderEntityTypeForm(item);
                break;
            case 'entities':
                html = this.renderEntityForm(item);
                break;
            case 'tags':
                html = this.renderTagForm(item);
                break;
            case 'workflows':
                html = this.renderWorkflowForm(item);
                break;
            case 'users':
                html = this.renderUserForm(item);
                break;
            case 'roles':
                html = this.renderRoleForm(item);
                break;
            case 'groups':
                html = this.renderGroupForm(item);
                break;
            case 'namespaces':
                html = this.renderNamespaceForm(item);
                break;
            case 'webhooks':
                html = this.renderWebhookForm(item);
                break;
            case 'attachment-types':
                html = this.renderAttachmentTypeForm(item);
                break;
            case 'attachments':
                html = this.renderAttachmentForm(item);
                break;
        }

        $('#modal-body').html(html);
    },

    renderEnvironmentForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="production">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="3">${item?.description || ''}</textarea>
                </div>
            </div>
        `;
    },

    renderCategoryForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-category">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="3">${item?.description || ''}</textarea>
                </div>
            </div>
        `;
    },

    renderEntityTypeForm: function(item) {
        const schemaStr = item?.schema ? JSON.stringify(item.schema, null, 2) : '';
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-entity-type">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="2">${item?.description || ''}</textarea>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">JSON Schema</label>
                    <textarea id="form-schema" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="6" placeholder='{"type": "object", "properties": {...}}'>${schemaStr}</textarea>
                </div>
            </div>
        `;
    },

    renderEntityForm: function(item) {
        const dataStr = item?.data ? JSON.stringify(item.data, null, 2) : '';
        const attachmentIdsJson = JSON.stringify(item?.attachment_ids || []);
        // Format dates for datetime-local input
        const formatDateTimeLocal = (dateStr) => {
            if (!dateStr) return '';
            const d = new Date(dateStr);
            return d.toISOString().slice(0, 16);
        };
        const publishAt = formatDateTimeLocal(item?.publish_at);
        const unpublishAt = formatDateTimeLocal(item?.unpublish_at);
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-entity">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Entity Type *</label>
                    <select id="form-entity-type-id" class="w-full border rounded px-3 py-2" onchange="App.onEntityTypeChange()">
                        <option value="">Select entity type...</option>
                    </select>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Status</label>
                    <select id="form-status" class="w-full border rounded px-3 py-2">
                        <option value="draft" ${item?.status === 'draft' ? 'selected' : ''}>Draft</option>
                        <option value="published" ${item?.status === 'published' ? 'selected' : ''}>Published</option>
                        <option value="archived" ${item?.status === 'archived' ? 'selected' : ''}>Archived</option>
                    </select>
                </div>
                <div class="border-t pt-4">
                    <label class="block text-sm font-medium text-gray-700 mb-2">Scheduling</label>
                    <div class="grid grid-cols-2 gap-4">
                        <div>
                            <label class="block text-xs text-gray-600 mb-1">Publish At</label>
                            <input type="datetime-local" id="form-publish-at" value="${publishAt}"
                                class="w-full border rounded px-3 py-2" onchange="App.validateSchedule()">
                            <p class="text-xs text-gray-500 mt-1">When to auto-publish</p>
                        </div>
                        <div>
                            <label class="block text-xs text-gray-600 mb-1">Unpublish At</label>
                            <input type="datetime-local" id="form-unpublish-at" value="${unpublishAt}"
                                class="w-full border rounded px-3 py-2" onchange="App.validateSchedule()">
                            <p class="text-xs text-gray-500 mt-1">When to auto-unpublish</p>
                        </div>
                    </div>
                    <div id="schedule-validation-error" class="text-red-600 text-sm mt-2 hidden"></div>
                    <button type="button"
                        class="mt-2 px-3 py-1 text-sm border rounded hover:bg-gray-50 text-gray-600"
                        onclick="App.clearSchedule()">
                        Clear Schedule
                    </button>
                </div>
                <div id="dynamic-form-container"></div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Data (JSON) *</label>
                    <textarea id="form-data" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="6" required>${dataStr}</textarea>
                    <p class="text-xs text-gray-500 mt-1">When entity type has a schema, a dynamic form will appear above.</p>
                </div>
                <div class="border-t pt-4">
                    <label class="block text-sm font-medium text-gray-700 mb-1">Attachments</label>
                    <div class="flex gap-2">
                        <input type="hidden" id="form-attachment-ids" data-attachment-field="entity-attachments"
                            value='${attachmentIdsJson.replace(/'/g, "&#39;")}'>
                        <button type="button"
                            class="px-4 py-2 border rounded hover:bg-gray-50 flex items-center gap-2"
                            onclick="AttachmentPicker.openFromField('entity-attachments', true)">
                            <span>&#128206;</span>
                            <span>Select Attachments</span>
                        </button>
                        <button type="button"
                            class="px-4 py-2 border rounded hover:bg-gray-50 text-red-600"
                            onclick="AttachmentPicker.clearField('entity-attachments', true)"
                            title="Clear selection">
                            &times;
                        </button>
                    </div>
                    <div id="attachment-preview-entity-attachments" class="mt-2 flex flex-wrap gap-2"></div>
                    <p class="text-xs text-gray-500 mt-1">Link files to this entity version.</p>
                </div>
            </div>
        `;
    },

    validateSchedule: function() {
        const publishAt = $('#form-publish-at').val();
        const unpublishAt = $('#form-unpublish-at').val();
        const errorDiv = $('#schedule-validation-error');

        if (publishAt && unpublishAt) {
            const pubDate = new Date(publishAt);
            const unpubDate = new Date(unpublishAt);

            if (unpubDate <= pubDate) {
                errorDiv.text('Unpublish date must be after publish date').removeClass('hidden');
                return false;
            }
        }

        errorDiv.addClass('hidden');
        return true;
    },

    clearSchedule: function() {
        $('#form-publish-at').val('');
        $('#form-unpublish-at').val('');
        $('#schedule-validation-error').addClass('hidden');
    },

    renderTagForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-tag">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Slug</label>
                    <input type="text" id="form-slug" value="${item?.slug || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="auto-generated-if-empty">
                </div>
            </div>
        `;
    },

    renderWorkflowForm: function(item) {
        const stepsJson = item?.steps ? JSON.stringify(item.steps, null, 2) : '[\n  {\n    "name": "Draft",\n    "status": "draft",\n    "is_initial": true,\n    "is_final": false\n  },\n  {\n    "name": "Published",\n    "status": "published",\n    "is_initial": false,\n    "is_final": true\n  }\n]';
        const transitionsJson = item?.transitions ? JSON.stringify(item.transitions, null, 2) : '[\n  {\n    "name": "Publish",\n    "from_step_id": "<draft-step-id>",\n    "to_step_id": "<published-step-id>"\n  }\n]';

        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-workflow">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="2">${item?.description || ''}</textarea>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Entity Type</label>
                    <select id="form-entity-type-id" class="w-full border rounded px-3 py-2">
                        <option value="">Any entity type</option>
                    </select>
                    <p class="text-xs text-gray-500 mt-1">Optional: Restrict workflow to specific entity type</p>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Steps (JSON) *</label>
                    <textarea id="form-steps" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="8">${stepsJson}</textarea>
                    <p class="text-xs text-gray-500 mt-1">Define workflow steps with name, status, is_initial, is_final</p>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Transitions (JSON) *</label>
                    <textarea id="form-transitions" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="6">${transitionsJson}</textarea>
                    <p class="text-xs text-gray-500 mt-1">Define transitions with name, from_step_id, to_step_id. Use step IDs returned after creating the workflow.</p>
                </div>
            </div>
        `;
    },

    renderUserForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="user-external-id">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Email *</label>
                    <input type="email" id="form-email" value="${item?.email || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Password ${item ? '(leave blank to keep current)' : '*'}</label>
                    <input type="password" id="form-password" class="w-full border rounded px-3 py-2"
                        ${item ? '' : 'required'}>
                </div>
                <div class="flex items-center gap-2">
                    <input type="checkbox" id="form-is-active" ${item?.is_active !== false ? 'checked' : ''}>
                    <label class="text-sm font-medium text-gray-700">Active</label>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Roles</label>
                    <select id="form-role-ids" class="w-full border rounded px-3 py-2" multiple size="4">
                    </select>
                    <p class="text-xs text-gray-500 mt-1">Hold Ctrl/Cmd to select multiple roles</p>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Groups</label>
                    <select id="form-group-ids" class="w-full border rounded px-3 py-2" multiple size="4">
                    </select>
                    <p class="text-xs text-gray-500 mt-1">Hold Ctrl/Cmd to select multiple groups</p>
                </div>
            </div>
        `;
    },

    renderRoleForm: function(item) {
        const permissionsJson = item?.permissions ? JSON.stringify(item.permissions, null, 2) : '{\n  "entities": ["create", "read", "update", "delete"],\n  "categories": ["read"]\n}';

        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="role-external-id">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="2">${item?.description || ''}</textarea>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Permissions (JSON) *</label>
                    <textarea id="form-permissions" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="8">${permissionsJson}</textarea>
                    <p class="text-xs text-gray-500 mt-1">Format: {"resource": ["permission1", "permission2"]}. Resources: tenants, environments, users, roles, user_groups, categories, tags, entity_types, entities, workflows. Permissions: create, read, update, delete.</p>
                </div>
            </div>
        `;
    },

    renderGroupForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="group-external-id">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="2">${item?.description || ''}</textarea>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Roles</label>
                    <select id="form-role-ids" class="w-full border rounded px-3 py-2" multiple size="4">
                    </select>
                    <p class="text-xs text-gray-500 mt-1">Hold Ctrl/Cmd to select multiple roles</p>
                </div>
            </div>
        `;
    },

    renderAttachmentTypeForm: function(item) {
        const mimeTypes = item?.allowed_mime_types ? item.allowed_mime_types.join(', ') : '';

        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="attachment-type-id">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="2">${item?.description || ''}</textarea>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Allowed MIME Types</label>
                    <input type="text" id="form-mime-types" value="${mimeTypes}"
                        class="w-full border rounded px-3 py-2" placeholder="image/*, application/pdf">
                    <p class="text-xs text-gray-500 mt-1">Comma-separated list. Use * for wildcards (e.g., image/*)</p>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Max File Size (bytes)</label>
                    <input type="number" id="form-max-file-size" value="${item?.max_file_size || 0}"
                        class="w-full border rounded px-3 py-2" min="0">
                    <p class="text-xs text-gray-500 mt-1">0 = Unlimited</p>
                </div>
            </div>
        `;
    },

    renderAttachmentForm: function(item) {
        if (item) {
            return `
                <div class="space-y-4">
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                        <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                            class="w-full border rounded px-3 py-2">
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Filename</label>
                        <input type="text" value="${item?.filename || ''}"
                            class="w-full border rounded px-3 py-2 bg-gray-100" disabled>
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">MIME Type</label>
                        <input type="text" value="${item?.mime_type || ''}"
                            class="w-full border rounded px-3 py-2 bg-gray-100" disabled>
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Size</label>
                        <input type="text" value="${item?.size_display || ''}"
                            class="w-full border rounded px-3 py-2 bg-gray-100" disabled>
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Metadata (JSON)</label>
                        <textarea id="form-metadata" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="4">${JSON.stringify(item?.metadata || {}, null, 2)}</textarea>
                    </div>
                </div>
            `;
        }

        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Attachment Type *</label>
                    <select id="form-attachment-type-id" class="w-full border rounded px-3 py-2" required>
                        <option value="">Select attachment type...</option>
                    </select>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">File *</label>
                    <input type="file" id="form-file" class="w-full border rounded px-3 py-2" required>
                </div>
            </div>
        `;
    },

    // ===== Namespaces =====

    renderNamespaces: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'Description']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 text-sm text-gray-500 max-w-xs truncate">${item.description || '-'}</td>
                    ${this.renderActions(item.id)}
                </tr>
            `);
        });
    },

    renderNamespaceForm: function(item) {
        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-namespace">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Description</label>
                    <textarea id="form-description" class="w-full border rounded px-3 py-2" rows="3">${item?.description || ''}</textarea>
                </div>
            </div>
        `;
    },

    // ===== Webhooks =====

    renderWebhooks: function(data) {
        this.renderTableHeader(['External ID', 'Name', 'URL', 'Events', 'Status']);
        const tbody = $('#table-body');
        tbody.empty();

        if (data.length === 0) {
            $('#empty-state').show();
            $('table').hide();
            return;
        }

        $('#empty-state').hide();
        $('table').show();

        data.forEach(item => {
            const statusClass = item.is_active ? 'bg-green-100 text-green-800' : 'bg-gray-100 text-gray-800';
            const statusText = item.is_active ? 'Active' : 'Inactive';
            const eventsDisplay = item.events?.length > 2
                ? `${item.events.slice(0, 2).join(', ')}...`
                : (item.events?.join(', ') || '*');

            tbody.append(`
                <tr>
                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900">${item.external_id}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${item.name}</td>
                    <td class="px-6 py-4 text-sm text-gray-500 max-w-xs truncate">${item.url}</td>
                    <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">${eventsDisplay}</td>
                    <td class="px-6 py-4 whitespace-nowrap">
                        <span class="px-2 py-1 text-xs rounded ${statusClass}">${statusText}</span>
                    </td>
                    <td class="px-6 py-4 text-right text-sm font-medium">
                        <button class="text-green-600 hover:text-green-900 mr-3" onclick="App.testWebhook('${item.id}')">Test</button>
                        <button class="text-blue-600 hover:text-blue-900 mr-3" onclick="App.editItem('${item.id}')">Edit</button>
                        <button class="text-red-600 hover:text-red-900" onclick="App.deleteItem('${item.id}')">Delete</button>
                    </td>
                </tr>
            `);
        });
    },

    renderWebhookForm: function(item) {
        const eventsStr = item?.events ? item.events.join(', ') : '*';
        const headersStr = item?.headers ? JSON.stringify(item.headers, null, 2) : '';

        return `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">External ID</label>
                    <input type="text" id="form-external-id" value="${item?.external_id || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="my-webhook">
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Name *</label>
                    <input type="text" id="form-name" value="${item?.name || ''}"
                        class="w-full border rounded px-3 py-2" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">URL *</label>
                    <input type="url" id="form-url" value="${item?.url || ''}"
                        class="w-full border rounded px-3 py-2" placeholder="https://example.com/webhook" required>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Events</label>
                    <input type="text" id="form-events" value="${eventsStr}"
                        class="w-full border rounded px-3 py-2" placeholder="entity.created, entity.updated">
                    <p class="text-xs text-gray-500 mt-1">Comma-separated. Use * for all events. Events: entity.*, category.*, workflow.transition</p>
                </div>
                <div>
                    <label class="flex items-center text-sm font-medium text-gray-700">
                        <input type="checkbox" id="form-is-active" ${item?.is_active !== false ? 'checked' : ''} class="mr-2">
                        Active
                    </label>
                </div>
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-1">Custom Headers (JSON)</label>
                    <textarea id="form-headers" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="3" placeholder='{"X-Custom-Header": "value"}'>${headersStr}</textarea>
                </div>
                <div class="grid grid-cols-2 gap-4">
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Timeout (seconds)</label>
                        <input type="number" id="form-timeout" value="${item?.timeout_secs || 30}"
                            class="w-full border rounded px-3 py-2" min="1" max="120">
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Max Retries</label>
                        <input type="number" id="form-max-retries" value="${item?.max_retries || 3}"
                            class="w-full border rounded px-3 py-2" min="0" max="10">
                    </div>
                </div>
            </div>
        `;
    },

    testWebhook: async function(id) {
        try {
            this.showToast('Sending test webhook...', 'success');
            await API.webhooks.test(this.currentTenant, id);
            this.showToast('Test webhook sent successfully', 'success');
        } catch (e) {
            this.showToast(`Failed to send test webhook: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    saveItem: async function() {
        // Handle special save actions
        if (this.editingItem && this.editingItem.action === 'import-translations') {
            await this.importTranslations();
            return;
        }

        try {
            const data = this.collectFormData();

            if (!data) return;

            if (this.editingItem) {
                await this.updateItem(data);
            } else {
                await this.createItem(data);
            }

            // Clear any autosaved draft on successful save
            if (typeof Autosave !== 'undefined') {
                Autosave.clearDraft();
            }

            this.hideModal();
            this.showToast('Item saved successfully', 'success');
            this.loadData(this.currentSection);
        } catch (e) {
            this.showToast(`Failed to save: ${e.message || 'Unknown error'}`, 'error');
        }
    },

    collectFormData: function() {
        const externalId = $('#form-external-id').val().trim();
        let data = {};

        if (externalId) {
            data.external_id = externalId;
        }

        switch (this.currentSection) {
            case 'environments':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'categories':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'entity-types':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;
                const schemaStr = $('#form-schema').val().trim();

                if (schemaStr) {
                    try {
                        data.schema = JSON.parse(schemaStr);
                    } catch (e) {
                        this.showToast('Invalid JSON schema', 'error');
                        return null;
                    }
                }

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'entities':
                data.entity_type_id = $('#form-entity-type-id').val();
                data.status = $('#form-status').val();

                // Use dynamic form if available, otherwise fall back to JSON textarea
                if ($('#dynamic-form-container [data-field]').length > 0) {
                    data.data = this.collectDynamicFormData();
                } else {
                    const dataStr = $('#form-data').val().trim();

                    try {
                        data.data = JSON.parse(dataStr);
                    } catch (e) {
                        this.showToast('Invalid JSON data', 'error');
                        return null;
                    }
                }

                // Collect attachment IDs
                const attachmentIdsStr = $('#form-attachment-ids').val();

                if (attachmentIdsStr) {
                    try {
                        data.attachment_ids = JSON.parse(attachmentIdsStr);
                    } catch (e) {
                        data.attachment_ids = [];
                    }
                }

                // Collect schedule fields
                const publishAt = $('#form-publish-at').val();
                const unpublishAt = $('#form-unpublish-at').val();

                if (publishAt) {
                    data.publish_at = new Date(publishAt).toISOString();
                }

                if (unpublishAt) {
                    data.unpublish_at = new Date(unpublishAt).toISOString();
                }

                // Validate schedule
                if (!this.validateSchedule()) {
                    return null;
                }

                if (!data.entity_type_id) {
                    this.showToast('Entity type is required', 'error');
                    return null;
                }
                break;

            case 'tags':
                data.name = $('#form-name').val().trim();
                const slug = $('#form-slug').val().trim();

                if (slug) {
                    data.slug = slug;
                }

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'workflows':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                const entityTypeId = $('#form-entity-type-id').val();

                if (entityTypeId) {
                    data.entity_type_id = entityTypeId;
                }

                const stepsStr = $('#form-steps').val().trim();
                const transitionsStr = $('#form-transitions').val().trim();

                try {
                    data.steps = JSON.parse(stepsStr);
                } catch (e) {
                    this.showToast('Invalid JSON in steps', 'error');
                    return null;
                }

                try {
                    data.transitions = JSON.parse(transitionsStr);
                } catch (e) {
                    this.showToast('Invalid JSON in transitions', 'error');
                    return null;
                }

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'users':
                data.name = $('#form-name').val().trim();
                data.email = $('#form-email').val().trim();

                const password = $('#form-password').val();

                if (password) {
                    data.password = password;
                }
                data.is_active = $('#form-is-active').is(':checked');
                data.role_ids = $('#form-role-ids').val() || [];
                data.group_ids = $('#form-group-ids').val() || [];

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }

                if (!data.email) {
                    this.showToast('Email is required', 'error');
                    return null;
                }

                if (!this.editingItem && !password) {
                    this.showToast('Password is required for new users', 'error');
                    return null;
                }
                break;

            case 'roles':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                const permissionsStr = $('#form-permissions').val().trim();

                try {
                    data.permissions = JSON.parse(permissionsStr);
                } catch (e) {
                    this.showToast('Invalid JSON in permissions', 'error');
                    return null;
                }

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'groups':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;
                data.role_ids = $('#form-role-ids').val() || [];

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'namespaces':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'webhooks':
                data.name = $('#form-name').val().trim();
                data.url = $('#form-url').val().trim();
                data.is_active = $('#form-is-active').is(':checked');

                const eventsStr = $('#form-events').val().trim();

                if (eventsStr) {
                    data.events = eventsStr.split(',').map(s => s.trim()).filter(s => s);
                } else {
                    data.events = ['*'];
                }

                const headersStr = $('#form-headers').val().trim();

                if (headersStr) {
                    try {
                        data.headers = JSON.parse(headersStr);
                    } catch (e) {
                        this.showToast('Invalid JSON in headers', 'error');
                        return null;
                    }
                }

                const timeoutSecs = parseInt($('#form-timeout').val());

                if (timeoutSecs) {
                    data.timeout_secs = timeoutSecs;
                }

                const maxRetries = parseInt($('#form-max-retries').val());

                if (maxRetries !== undefined && !isNaN(maxRetries)) {
                    data.max_retries = maxRetries;
                }

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }

                if (!data.url) {
                    this.showToast('URL is required', 'error');
                    return null;
                }
                break;

            case 'attachment-types':
                data.name = $('#form-name').val().trim();
                data.description = $('#form-description').val().trim() || null;

                const mimeTypesStr = $('#form-mime-types').val().trim();

                if (mimeTypesStr) {
                    data.allowed_mime_types = mimeTypesStr.split(',').map(s => s.trim()).filter(s => s);
                }
                data.max_file_size = parseInt($('#form-max-file-size').val()) || 0;

                if (!data.name) {
                    this.showToast('Name is required', 'error');
                    return null;
                }
                break;

            case 'attachments':
                if (this.editingItem) {
                    const metadataStr = $('#form-metadata').val().trim();

                    try {
                        data.metadata = JSON.parse(metadataStr);
                    } catch (e) {
                        this.showToast('Invalid JSON in metadata', 'error');
                        return null;
                    }
                } else {
                    data._isUpload = true;
                    data.attachment_type_id = $('#form-attachment-type-id').val();
                    data.file = $('#form-file')[0]?.files[0];

                    if (!data.attachment_type_id) {
                        this.showToast('Attachment type is required', 'error');
                        return null;
                    }

                    if (!data.file) {
                        this.showToast('File is required', 'error');
                        return null;
                    }
                }
                break;
        }

        return data;
    },

    createItem: async function(data) {
        switch (this.currentSection) {
            case 'environments':
                return API.environments.create(this.currentTenant, data);
            case 'categories':
                return API.categories.create(this.currentTenant, data);
            case 'entity-types':
                return API.entityTypes.create(this.currentTenant, data);
            case 'entities':
                return API.entities.create(this.currentTenant, data);
            case 'tags':
                return API.tags.create(this.currentTenant, data);
            case 'workflows':
                return API.workflows.create(this.currentTenant, data);
            case 'users':
                return API.users.create(this.currentTenant, data);
            case 'roles':
                return API.roles.create(this.currentTenant, data);
            case 'groups':
                return API.groups.create(this.currentTenant, data);
            case 'namespaces':
                return API.namespaces.create(this.currentTenant, data);
            case 'webhooks':
                return API.webhooks.create(this.currentTenant, data);
            case 'attachment-types':
                return API.attachmentTypes.create(this.currentTenant, data);
            case 'attachments':
                if (data._isUpload) {
                    return API.attachments.upload(this.currentTenant, data.attachment_type_id, data.file);
                }
                return null;
        }
    },

    updateItem: async function(data) {
        switch (this.currentSection) {
            case 'environments':
                return API.environments.update(this.currentTenant, this.editingItem.id, data);
            case 'categories':
                return API.categories.update(this.currentTenant, this.editingItem.id, data);
            case 'entity-types':
                return API.entityTypes.update(this.currentTenant, this.editingItem.id, data);
            case 'entities':
                return API.entities.update(this.currentTenant, this.editingItem.id, data);
            case 'tags':
                return API.tags.update(this.currentTenant, this.editingItem.id, data);
            case 'workflows':
                return API.workflows.update(this.currentTenant, this.editingItem.id, data);
            case 'users':
                return API.users.update(this.currentTenant, this.editingItem.id, data);
            case 'roles':
                return API.roles.update(this.currentTenant, this.editingItem.id, data);
            case 'groups':
                return API.groups.update(this.currentTenant, this.editingItem.id, data);
            case 'namespaces':
                return API.namespaces.update(this.currentTenant, this.editingItem.id, data);
            case 'webhooks':
                return API.webhooks.update(this.currentTenant, this.editingItem.id, data);
            case 'attachment-types':
                return API.attachmentTypes.update(this.currentTenant, this.editingItem.id, data);
            case 'attachments':
                return API.attachments.update(this.currentTenant, this.editingItem.id, data);
        }
    },

    showModal: function() {
        $('#modal').addClass('show');

        if (this.currentSection === 'entities' || this.currentSection === 'workflows') {
            this.loadEntityTypesForSelect();
        }

        if (this.currentSection === 'entities' && typeof AttachmentPicker !== 'undefined') {
            // Initialize entity-level attachment preview
            setTimeout(() => AttachmentPicker.updatePreview('entity-attachments', true), 100);
        }

        if (this.currentSection === 'users') {
            this.loadRolesAndGroupsForSelect();
        }

        if (this.currentSection === 'attachments' && !this.editingItem) {
            this.loadAttachmentTypesForSelect();
        }

        if (this.currentSection === 'groups') {
            this.loadRolesForSelect();
        }
    },

    loadRolesForSelect: async function() {
        try {
            const response = await API.roles.list(this.currentTenant);
            const roles = response.data || response;
            const select = $('#form-role-ids');
            select.empty();

            const selectedRoleIds = this.editingItem?.role_ids || [];

            roles.forEach(r => {
                const selected = selectedRoleIds.includes(r.id) ? 'selected' : '';
                select.append(`<option value="${r.id}" ${selected}>${r.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load roles:', e);
        }
    },

    loadAttachmentTypesForSelect: async function() {
        try {
            const response = await API.attachmentTypes.list(this.currentTenant);
            const types = response.data || response;
            const select = $('#form-attachment-type-id');
            select.find('option:not(:first)').remove();

            types.forEach(t => {
                select.append(`<option value="${t.id}">${t.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load attachment types:', e);
        }
    },

    loadRolesAndGroupsForSelect: async function() {
        try {
            const [rolesRes, groupsRes] = await Promise.all([
                API.roles.list(this.currentTenant),
                API.groups.list(this.currentTenant)
            ]);

            const roles = rolesRes.data || rolesRes;
            const groups = groupsRes.data || groupsRes;

            const roleSelect = $('#form-role-ids');
            const groupSelect = $('#form-group-ids');

            roleSelect.empty();
            groupSelect.empty();

            const selectedRoleIds = this.editingItem?.role_ids || [];
            const selectedGroupIds = this.editingItem?.group_ids || [];

            roles.forEach(r => {
                const selected = selectedRoleIds.includes(r.id) ? 'selected' : '';
                roleSelect.append(`<option value="${r.id}" ${selected}>${r.name}</option>`);
            });

            groups.forEach(g => {
                const selected = selectedGroupIds.includes(g.id) ? 'selected' : '';
                groupSelect.append(`<option value="${g.id}" ${selected}>${g.name}</option>`);
            });
        } catch (e) {
            console.error('Failed to load roles/groups:', e);
        }
    },

    hideModal: function() {
        $('#modal').removeClass('show');
        $('#modal-save').show();

        // Clean up rich text editors
        if (typeof RichText !== 'undefined') {
            RichText.destroyAll();
        }

        // Cancel autosave
        if (typeof Autosave !== 'undefined') {
            Autosave.cancel();
        }

        this.editingItem = null;
    },

    showDeleteModal: function() {
        $('#delete-modal').addClass('show');
    },

    hideDeleteModal: function() {
        $('#delete-modal').removeClass('show');
        this.editingItem = null;
    },

    loadEntityTypesForSelect: async function() {
        try {
            const response = await API.entityTypes.list(this.currentTenant);
            const types = response.data || response;
            const select = $('#form-entity-type-id');
            select.find('option:not(:first)').remove();

            types.forEach(t => {
                const selected = this.editingItem?.entity_type_id === t.id ? 'selected' : '';
                select.append(`<option value="${t.id}" ${selected}>${t.name} (${t.external_id})</option>`);
            });

            // Trigger dynamic form generation if editing an entity
            if (this.editingItem?.entity_type_id) {
                await this.onEntityTypeChange();
            }
        } catch (e) {
            console.error('Failed to load entity types:', e);
        }
    },

    showToast: function(message, type) {
        const toast = $('#toast');
        const inner = toast.find('div');
        const bgClass = type === 'error' ? 'bg-red-500 text-white' : 'bg-green-500 text-white';

        inner.removeClass('bg-red-500 bg-green-500').addClass(bgClass);
        inner.text(message);
        toast.removeClass('hidden');

        setTimeout(() => toast.addClass('hidden'), 3000);
    },

    // Entity type cache for dynamic forms
    entityTypeCache: {},

    loadEntityTypeSchema: async function(entityTypeId) {
        if (this.entityTypeCache[entityTypeId]) {
            return this.entityTypeCache[entityTypeId];
        }

        try {
            const entityType = await API.entityTypes.get(this.currentTenant, entityTypeId);
            this.entityTypeCache[entityTypeId] = entityType;
            return entityType;
        } catch (e) {
            console.error('Failed to load entity type:', e);
            return null;
        }
    },

    onEntityTypeChange: async function() {
        const entityTypeId = $('#form-entity-type-id').val();

        if (!entityTypeId) {
            $('#dynamic-form-container').html('');
            $('#form-data').closest('div').show();

            // Destroy any existing rich text editors
            if (typeof RichText !== 'undefined') {
                RichText.destroyAll();
            }
            return;
        }

        const entityType = await this.loadEntityTypeSchema(entityTypeId);

        if (entityType && entityType.schema && Object.keys(entityType.schema).length > 0) {
            const formHtml = SchemaForm.generate(entityType.schema, entityType.form_schema, this.editingItem?.data);
            $('#dynamic-form-container').html(formHtml);
            $('#form-data').closest('div').hide();

            // Initialize attachment previews if any attachment fields exist
            if (typeof AttachmentPicker !== 'undefined') {
                AttachmentPicker.initializePreviews();
            }

            // Initialize rich text editors
            if (typeof RichText !== 'undefined') {
                setTimeout(() => {
                    $('#dynamic-form-container [data-rich-text="true"]').each((_, input) => {
                        const fieldName = $(input).data('field');
                        const value = $(input).val() || this.editingItem?.data?.[fieldName] || '';
                        RichText.initEditor(fieldName, value);
                    });
                }, 100);
            }

            // Initialize drag-and-drop for form groups if Sortable is available
            if (typeof Sortable !== 'undefined') {
                this.initFormSortable();
            }
        } else {
            $('#dynamic-form-container').html('');
            $('#form-data').closest('div').show();
        }
    },

    initFormSortable: function() {
        const $container = $('#dynamic-form-container');
        const $groups = $container.find('.border.rounded-lg.overflow-hidden');

        if ($groups.length > 1) {
            new Sortable($container[0], {
                animation: 150,
                handle: '.bg-gray-100',
                ghostClass: 'opacity-50',
                onEnd: () => {
                    // Field order changed - could save this preference
                }
            });
        }
    },

    collectDynamicFormData: function() {
        const data = {};
        $('#dynamic-form-container [data-field]').each(function() {
            const field = $(this).data('field');
            const type = $(this).data('type') || 'string';
            const isRichText = $(this).data('rich-text') === true;
            let value = $(this).val();

            // Get rich text content from Quill editor if applicable
            if (isRichText && typeof RichText !== 'undefined' && RichText.editors[field]) {
                value = RichText.getHtml(field);
            }

            if (type === 'number' || type === 'integer') {
                value = value === '' ? null : Number(value);
            } else if (type === 'boolean') {
                value = $(this).is(':checked');
            } else if (type === 'array') {
                try {
                    value = JSON.parse(value || '[]');
                } catch (e) {
                    value = [];
                }
            } else if (type === 'object') {
                try {
                    value = JSON.parse(value || '{}');
                } catch (e) {
                    value = {};
                }
            }

            data[field] = value;
        });
        return data;
    },

    showPromoteModal: async function(resourceId, currentVersion, resourceType = 'entities') {
        try {
            await this.loadEnvironmentsCache();

            // Get resource to see current environment assignments
            const apiMap = {
                'entities': API.entities,
                'categories': API.categories,
                'entity-types': API.entityTypes
            };
            const api = apiMap[resourceType];
            const resource = await api.get(this.currentTenant, resourceId);
            const currentEnvIds = resource.environment_ids || [];

            const allEnvs = Object.values(this.environmentsCache);

            if (allEnvs.length === 0) {
                this.showToast('No environments available. Create one first.', 'error');
                return;
            }

            const promotedEnvs = allEnvs.filter(env => currentEnvIds.includes(env.id));
            const availableEnvs = allEnvs.filter(env => !currentEnvIds.includes(env.id));

            const promotedHtml = promotedEnvs.length > 0
                ? promotedEnvs.map(env => `
                    <div class="flex justify-between items-center p-2 bg-green-50 rounded mb-2">
                        <span class="font-medium text-green-800">${env.name}</span>
                        <button onclick="App.demoteFromEnvironment('${resourceId}', ${currentVersion}, '${env.id}', '${resourceType}')"
                            class="text-red-600 hover:text-red-800 text-sm">Demote</button>
                    </div>
                `).join('')
                : '<p class="text-gray-500 text-sm">Not promoted to any environment</p>';

            const availableHtml = availableEnvs.length > 0
                ? availableEnvs.map(env => `
                    <div class="flex justify-between items-center p-2 bg-gray-50 rounded mb-2">
                        <span class="text-gray-700">${env.name}</span>
                        <button onclick="App.promoteToEnvironment('${resourceId}', ${currentVersion}, '${env.id}', '${resourceType}')"
                            class="text-green-600 hover:text-green-800 text-sm">Promote</button>
                    </div>
                `).join('')
                : '<p class="text-gray-500 text-sm">Already promoted to all environments</p>';

            const resourceLabel = resourceType === 'entity-types' ? 'Entity Type' : resourceType.slice(0, -1);

            const modalHtml = `
                <div class="space-y-4">
                    <div class="text-sm text-gray-600 mb-4">
                        Managing environments for ${resourceLabel} <strong>v${currentVersion}</strong>
                    </div>
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Currently Promoted To:</h4>
                        ${promotedHtml}
                    </div>
                    <div class="border-t pt-4">
                        <h4 class="font-medium text-gray-800 mb-2">Available Environments:</h4>
                        ${availableHtml}
                    </div>
                </div>
            `;

            this.editingItem = { id: resourceId, version: currentVersion, resourceType };
            $('#modal-title').text('Environment Promotion');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load promotion data: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    promoteToEnvironment: async function(resourceId, version, environmentId, resourceType = 'entities') {
        try {
            const apiMap = {
                'entities': API.entities,
                'categories': API.categories,
                'entity-types': API.entityTypes
            };
            const api = apiMap[resourceType];

            await api.promote(this.currentTenant, resourceId, {
                version: version,
                environment_id: environmentId
            });
            this.showToast('Successfully promoted to environment', 'success');
            this.hideModal();
            this.loadData(this.currentSection);
        } catch (e) {
            this.showToast('Failed to promote: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    demoteFromEnvironment: async function(resourceId, version, environmentId, resourceType = 'entities') {
        try {
            const apiMap = {
                'entities': API.entities,
                'categories': API.categories,
                'entity-types': API.entityTypes
            };
            const api = apiMap[resourceType];

            await api.demote(this.currentTenant, resourceId, {
                version: version,
                environment_id: environmentId
            });
            this.showToast('Successfully demoted from environment', 'success');
            this.hideModal();
            this.loadData(this.currentSection);
        } catch (e) {
            this.showToast('Failed to demote: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    showVersionComparison: async function(entityId) {
        try {
            const versions = await API.entities.versions(this.currentTenant, entityId);
            const versionList = versions.data || versions;

            if (versionList.length < 2) {
                this.showToast('Need at least 2 versions to compare', 'error');
                return;
            }

            const versionOptions = versionList.map(v =>
                `<option value="${v.version}">v${v.version} - ${new Date(v.created_at).toLocaleString()}</option>`
            ).join('');

            const modalHtml = `
                <div class="space-y-4">
                    <div class="grid grid-cols-2 gap-4">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 mb-1">Version A</label>
                            <select id="compare-version-a" class="w-full border rounded px-3 py-2">
                                ${versionOptions}
                            </select>
                        </div>
                        <div>
                            <label class="block text-sm font-medium text-gray-700 mb-1">Version B</label>
                            <select id="compare-version-b" class="w-full border rounded px-3 py-2">
                                ${versionOptions}
                            </select>
                        </div>
                    </div>
                    <button onclick="App.compareVersions('${entityId}')" class="w-full bg-blue-500 text-white px-4 py-2 rounded hover:bg-blue-600">
                        Compare
                    </button>
                    <div id="comparison-result" class="hidden"></div>
                </div>
            `;

            this.editingItem = { id: entityId };
            $('#modal-title').text('Compare Versions');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');

            // Select first and last version by default
            if (versionList.length >= 2) {
                $('#compare-version-a').val(versionList[versionList.length - 2].version);
                $('#compare-version-b').val(versionList[versionList.length - 1].version);
            }
        } catch (e) {
            this.showToast('Failed to load versions: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    compareVersions: async function(entityId) {
        const versionA = $('#compare-version-a').val();
        const versionB = $('#compare-version-b').val();

        if (versionA === versionB) {
            this.showToast('Please select different versions', 'error');
            return;
        }

        try {
            const [a, b] = await Promise.all([
                API.entities.getVersion(this.currentTenant, entityId, versionA),
                API.entities.getVersion(this.currentTenant, entityId, versionB)
            ]);

            const diff = this.generateDiff(a.data || a, b.data || b);
            $('#comparison-result').html(diff).removeClass('hidden');
        } catch (e) {
            this.showToast('Failed to compare versions: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    generateDiff: function(objA, objB) {
        const allKeys = new Set([...Object.keys(objA), ...Object.keys(objB)]);
        let html = '<div class="bg-gray-50 rounded p-4 font-mono text-sm max-h-96 overflow-auto">';

        allKeys.forEach(key => {
            const valA = JSON.stringify(objA[key], null, 2) || 'undefined';
            const valB = JSON.stringify(objB[key], null, 2) || 'undefined';

            if (valA === valB) {
                html += `<div class="text-gray-600"><span class="text-gray-400">${key}:</span> ${this.escapeHtml(valA)}</div>`;
            } else {
                html += `<div class="bg-red-50 text-red-700 line-through"><span class="font-bold">- ${key}:</span> ${this.escapeHtml(valA)}</div>`;
                html += `<div class="bg-green-50 text-green-700"><span class="font-bold">+ ${key}:</span> ${this.escapeHtml(valB)}</div>`;
            }
        });

        html += '</div>';
        return html;
    },

    escapeHtml: function(str) {
        return String(str)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;');
    },

    showWorkflowTransitionModal: async function(entityId) {
        try {
            const transitionsData = await API.workflows.getTransitions(this.currentTenant, entityId);

            const currentStep = transitionsData.current_step;
            const availableTransitions = transitionsData.available_transitions || [];

            const currentStepHtml = currentStep
                ? `<div class="p-3 bg-blue-50 rounded">
                       <span class="font-medium text-blue-800">${currentStep.name}</span>
                       <span class="text-blue-600 text-sm ml-2">(${currentStep.status})</span>
                   </div>`
                : '<p class="text-gray-500">No current workflow step</p>';

            const transitionsHtml = availableTransitions.length > 0
                ? availableTransitions.map(t => `
                    <div class="flex justify-between items-center p-3 bg-gray-50 rounded">
                        <div>
                            <span class="font-medium">${t.transition.name}</span>
                            <span class="text-gray-500 text-sm ml-2">→ ${t.to_step.name}</span>
                        </div>
                        <button onclick="App.executeTransition('${entityId}', '${t.transition.id}')"
                            class="px-3 py-1 bg-green-500 text-white rounded text-sm hover:bg-green-600">
                            Execute
                        </button>
                    </div>
                `).join('')
                : '<p class="text-gray-500">No transitions available from current state</p>';

            const modalHtml = `
                <div class="space-y-4">
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Current Step</h4>
                        ${currentStepHtml}
                    </div>
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Available Transitions</h4>
                        <div class="space-y-2">
                            ${transitionsHtml}
                        </div>
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">Comment (optional)</label>
                        <textarea id="transition-comment" class="w-full border rounded px-3 py-2" rows="2" placeholder="Add a comment for this transition..."></textarea>
                    </div>
                </div>
            `;

            this.editingItem = { id: entityId };
            $('#modal-title').text('Workflow Transition');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            if (e.message && e.message.includes('No workflow found')) {
                this.showToast('No workflow configured for this entity type', 'error');
            } else {
                this.showToast('Failed to load workflow transitions: ' + (e.message || 'Unknown error'), 'error');
            }
        }
    },

    executeTransition: async function(entityId, transitionId) {
        try {
            const comment = $('#transition-comment').val().trim() || null;

            await API.workflows.transition(this.currentTenant, entityId, {
                transition_id: transitionId,
                comment: comment
            });

            this.showToast('Transition executed successfully', 'success');
            this.hideModal();
            this.loadData(this.currentSection);
        } catch (e) {
            this.showToast('Failed to execute transition: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    showWorkflowHistory: async function(entityId) {
        try {
            const history = await API.workflows.getHistory(this.currentTenant, entityId);

            const historyHtml = history.length > 0
                ? history.map(h => `
                    <div class="p-3 bg-gray-50 rounded">
                        <div class="flex justify-between">
                            <span class="text-sm text-gray-600">${new Date(h.created_at).toLocaleString()}</span>
                        </div>
                        <div class="mt-1">
                            <span class="text-gray-500">Step changed</span>
                            ${h.comment ? `<p class="text-sm text-gray-600 mt-1">${h.comment}</p>` : ''}
                        </div>
                    </div>
                `).join('')
                : '<p class="text-gray-500">No workflow history</p>';

            const modalHtml = `
                <div class="space-y-4">
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Transition History</h4>
                        <div class="space-y-2 max-h-96 overflow-auto">
                            ${historyHtml}
                        </div>
                    </div>
                </div>
            `;

            this.editingItem = { id: entityId };
            $('#modal-title').text('Workflow History');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load workflow history: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    // ===== Translation Management =====

    commonLocales: [
        { code: 'en', name: 'English' },
        { code: 'es', name: 'Spanish' },
        { code: 'fr', name: 'French' },
        { code: 'de', name: 'German' },
        { code: 'it', name: 'Italian' },
        { code: 'pt', name: 'Portuguese' },
        { code: 'zh', name: 'Chinese' },
        { code: 'ja', name: 'Japanese' },
        { code: 'ko', name: 'Korean' },
        { code: 'ar', name: 'Arabic' },
        { code: 'ru', name: 'Russian' },
        { code: 'nl', name: 'Dutch' },
        { code: 'pl', name: 'Polish' },
        { code: 'tr', name: 'Turkish' },
        { code: 'vi', name: 'Vietnamese' }
    ],

    showTranslationsModal: async function(resourceId, resourceType) {
        try {
            const api = resourceType === 'entity' ? API.entityTranslations : API.categoryTranslations;
            const response = await api.list(this.currentTenant, resourceId);
            const translations = response.translations || [];

            const existingLocales = translations.map(t => t.locale);
            const availableLocales = this.commonLocales.filter(l => !existingLocales.includes(l.code));

            const translationsHtml = translations.length > 0
                ? translations.map(t => {
                    const localeName = this.commonLocales.find(l => l.code === t.locale)?.name || t.locale;

                    return `
                        <div class="flex justify-between items-center p-3 bg-gray-50 rounded">
                            <div>
                                <span class="font-medium">${localeName}</span>
                                <span class="text-gray-500 text-sm ml-2">(${t.locale})</span>
                                <span class="text-xs text-gray-400 ml-2">Updated: ${new Date(t.updated_at).toLocaleDateString()}</span>
                            </div>
                            <div>
                                <button onclick="App.editTranslation('${resourceId}', '${resourceType}', '${t.locale}')"
                                    class="text-blue-600 hover:text-blue-800 text-sm mr-3">Edit</button>
                                <button onclick="App.deleteTranslation('${resourceId}', '${resourceType}', '${t.locale}')"
                                    class="text-red-600 hover:text-red-800 text-sm">Delete</button>
                            </div>
                        </div>
                    `;
                }).join('')
                : '<p class="text-gray-500 text-sm">No translations yet. Add one below.</p>';

            const localeOptions = availableLocales.map(l =>
                `<option value="${l.code}">${l.name} (${l.code})</option>`
            ).join('');

            const modalHtml = `
                <div class="space-y-4">
                    <div>
                        <h4 class="font-medium text-gray-800 mb-2">Existing Translations</h4>
                        <div class="space-y-2 max-h-60 overflow-auto">
                            ${translationsHtml}
                        </div>
                    </div>
                    ${availableLocales.length > 0 ? `
                        <div class="border-t pt-4">
                            <h4 class="font-medium text-gray-800 mb-2">Add New Translation</h4>
                            <div class="flex gap-2">
                                <select id="new-translation-locale" class="flex-1 border rounded px-3 py-2">
                                    <option value="">Select language...</option>
                                    ${localeOptions}
                                </select>
                                <button onclick="App.addTranslation('${resourceId}', '${resourceType}')"
                                    class="px-4 py-2 bg-indigo-500 text-white rounded hover:bg-indigo-600">
                                    Add
                                </button>
                            </div>
                        </div>
                    ` : ''}
                    <div class="border-t pt-4">
                        <h4 class="font-medium text-gray-800 mb-2">Bulk Operations</h4>
                        <div class="flex gap-2">
                            <button onclick="App.exportAllTranslations('${resourceType === 'entity' ? 'entities' : 'categories'}')"
                                class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 text-sm">
                                Export All ${resourceType === 'entity' ? 'Entity' : 'Category'} Translations
                            </button>
                            <button onclick="App.showImportTranslationsModal()"
                                class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 text-sm">
                                Import Translations
                            </button>
                        </div>
                    </div>
                </div>
            `;

            this.editingItem = { id: resourceId, resourceType };
            $('#modal-title').text('Manage Translations');
            $('#modal-body').html(modalHtml);
            $('#modal-save').hide();
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load translations: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    addTranslation: function(resourceId, resourceType) {
        const locale = $('#new-translation-locale').val();

        if (!locale) {
            this.showToast('Please select a language', 'error');
            return;
        }
        this.editTranslation(resourceId, resourceType, locale, true);
    },

    editTranslation: async function(resourceId, resourceType, locale, isNew = false) {
        try {
            const localeName = this.commonLocales.find(l => l.code === locale)?.name || locale;
            let translationData = {};
            let originalData = {};

            // Fetch original data for side-by-side comparison
            if (resourceType === 'entity') {
                originalData = await API.entities.get(this.currentTenant, resourceId);
            } else {
                originalData = await API.categories.get(this.currentTenant, resourceId);
            }

            if (!isNew) {
                const api = resourceType === 'entity' ? API.entityTranslations : API.categoryTranslations;
                translationData = await api.get(this.currentTenant, resourceId, locale);
            }

            let formHtml;

            if (resourceType === 'entity') {
                const originalJson = JSON.stringify(originalData.data || {}, null, 2);
                const dataJson = translationData.data ? JSON.stringify(translationData.data, null, 2) : '{\n  \n}';
                formHtml = `
                    <div class="space-y-4">
                        <div class="text-sm text-gray-600 mb-2">
                            ${isNew ? 'Creating' : 'Editing'} translation for <strong>${localeName} (${locale})</strong>
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label class="block text-sm font-medium text-gray-700 mb-1">Original Data (Read-only)</label>
                                <textarea class="w-full border rounded px-3 py-2 font-mono text-sm bg-gray-50" rows="12" readonly>${originalJson}</textarea>
                            </div>
                            <div>
                                <label class="block text-sm font-medium text-gray-700 mb-1">Translated Data (${localeName})</label>
                                <textarea id="translation-data" class="w-full border rounded px-3 py-2 font-mono text-sm" rows="12">${dataJson}</textarea>
                            </div>
                        </div>
                        <p class="text-xs text-gray-500">Translate the content on the right to match the original on the left.</p>
                    </div>
                `;
            } else {
                formHtml = `
                    <div class="space-y-4">
                        <div class="text-sm text-gray-600 mb-2">
                            ${isNew ? 'Creating' : 'Editing'} translation for <strong>${localeName} (${locale})</strong>
                        </div>
                        <div class="grid grid-cols-2 gap-4">
                            <div class="space-y-4">
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-1">Original Name</label>
                                    <input type="text" class="w-full border rounded px-3 py-2 bg-gray-50"
                                        value="${originalData.name || ''}" readonly>
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-1">Original Description</label>
                                    <textarea class="w-full border rounded px-3 py-2 bg-gray-50" rows="3" readonly>${originalData.description || ''}</textarea>
                                </div>
                            </div>
                            <div class="space-y-4">
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-1">Translated Name (${localeName}) *</label>
                                    <input type="text" id="translation-name" class="w-full border rounded px-3 py-2"
                                        value="${translationData.name || ''}" required>
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-gray-700 mb-1">Translated Description (${localeName})</label>
                                    <textarea id="translation-description" class="w-full border rounded px-3 py-2" rows="3">${translationData.description || ''}</textarea>
                                </div>
                            </div>
                        </div>
                    </div>
                `;
            }

            this.editingItem = { id: resourceId, resourceType, locale };
            $('#modal-title').text(`${isNew ? 'Add' : 'Edit'} Translation - ${localeName}`);
            $('#modal-body').html(formHtml);
            $('#modal-save').show().off('click').on('click', () => this.saveTranslation());
            $('#modal').addClass('show');
        } catch (e) {
            this.showToast('Failed to load translation: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    saveTranslation: async function() {
        try {
            const { id, resourceType, locale } = this.editingItem;
            const api = resourceType === 'entity' ? API.entityTranslations : API.categoryTranslations;

            let data;

            if (resourceType === 'entity') {
                const dataStr = $('#translation-data').val().trim();

                try {
                    data = { data: JSON.parse(dataStr) };
                } catch (e) {
                    this.showToast('Invalid JSON in translation data', 'error');
                    return;
                }
            } else {
                const name = $('#translation-name').val().trim();
                const description = $('#translation-description').val().trim();

                if (!name) {
                    this.showToast('Name is required', 'error');
                    return;
                }
                data = { name, description: description || null };
            }

            await api.upsert(this.currentTenant, id, locale, data);
            this.showToast('Translation saved successfully', 'success');
            this.showTranslationsModal(id, resourceType);
        } catch (e) {
            this.showToast('Failed to save translation: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    deleteTranslation: async function(resourceId, resourceType, locale) {
        const localeName = this.commonLocales.find(l => l.code === locale)?.name || locale;

        if (!confirm(`Are you sure you want to delete the ${localeName} translation?`)) {
            return;
        }

        try {
            const api = resourceType === 'entity' ? API.entityTranslations : API.categoryTranslations;
            await api.delete(this.currentTenant, resourceId, locale);
            this.showToast('Translation deleted successfully', 'success');
            this.showTranslationsModal(resourceId, resourceType);
        } catch (e) {
            this.showToast('Failed to delete translation: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    exportAllTranslations: async function(type) {
        try {
            const response = await API.translations.export(this.currentTenant, type);
            const yamlContent = this.jsonToYaml(response);

            // Create download
            const blob = new Blob([yamlContent], { type: 'text/yaml' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `translations-${type}-${this.currentTenant}.yaml`;
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
            URL.revokeObjectURL(url);

            this.showToast('Translations exported successfully', 'success');
        } catch (e) {
            this.showToast('Failed to export translations: ' + (e.message || 'Unknown error'), 'error');
        }
    },

    jsonToYaml: function(obj, indent = 0) {
        const spaces = '  '.repeat(indent);
        let yaml = '';

        if (Array.isArray(obj)) {
            obj.forEach(item => {
                yaml += `${spaces}- `;

                if (typeof item === 'object' && item !== null) {
                    const keys = Object.keys(item);

                    if (keys.length > 0) {
                        yaml += `${keys[0]}: ${this.formatYamlValue(item[keys[0]], indent + 1)}\n`;
                        keys.slice(1).forEach(key => {
                            yaml += `${spaces}  ${key}: ${this.formatYamlValue(item[key], indent + 1)}\n`;
                        });
                    }
                } else {
                    yaml += `${this.formatYamlValue(item, indent)}\n`;
                }
            });
        } else if (typeof obj === 'object' && obj !== null) {
            Object.keys(obj).forEach(key => {
                yaml += `${spaces}${key}: ${this.formatYamlValue(obj[key], indent)}\n`;
            });
        }

        return yaml;
    },

    formatYamlValue: function(value, indent) {
        if (value === null || value === undefined) {
            return 'null';
        }

        if (typeof value === 'string') {
            if (value.includes('\n') || value.includes(':') || value.includes('#')) {
                return `"${value.replace(/"/g, '\\"')}"`;
            }
            return value;
        }

        if (typeof value === 'number' || typeof value === 'boolean') {
            return String(value);
        }

        if (Array.isArray(value) || typeof value === 'object') {
            return '\n' + this.jsonToYaml(value, indent + 1);
        }

        return String(value);
    },

    showImportTranslationsModal: function() {
        const modalHtml = `
            <div class="space-y-4">
                <div>
                    <label class="block text-sm font-medium text-gray-700 mb-2">
                        Paste JSON data to import translations:
                    </label>
                    <textarea id="import-translations-data" rows="12"
                        class="w-full border rounded px-3 py-2 font-mono text-sm"
                        placeholder='{
  "entities": [
    {
      "external_id": "my-entity",
      "translations": [
        { "locale": "es", "data": { "title": "Mi Título" } }
      ]
    }
  ],
  "categories": [
    {
      "external_id": "my-category",
      "translations": [
        { "locale": "es", "name": "Mi Categoría", "description": "Descripción" }
      ]
    }
  ]
}'></textarea>
                </div>
                <div class="text-sm text-gray-500">
                    <p>Format: JSON with "entities" and/or "categories" arrays.</p>
                    <p>Each item needs an "external_id" and a "translations" array.</p>
                </div>
            </div>
        `;

        this.editingItem = { action: 'import-translations' };
        $('#modal-title').text('Import Translations');
        $('#modal-body').html(modalHtml);
        $('#modal-save').show().text('Import');
        $('#modal').addClass('show');
    },

    importTranslations: async function() {
        const dataStr = $('#import-translations-data').val().trim();

        if (!dataStr) {
            this.showToast('Please paste translation data to import', 'error');
            return;
        }

        try {
            const data = JSON.parse(dataStr);
            const result = await API.translations.import(this.currentTenant, data);

            let message = `Imported: ${result.entities_imported} entity translations, ${result.categories_imported} category translations`;

            if (result.errors && result.errors.length > 0) {
                message += `. Errors: ${result.errors.length}`;
                console.warn('Import errors:', result.errors);
            }

            this.showToast(message, 'success');
            this.closeModal();
            this.loadPage(this.currentPage);
        } catch (e) {
            if (e instanceof SyntaxError) {
                this.showToast('Invalid JSON format', 'error');
            } else {
                this.showToast('Failed to import translations: ' + (e.message || 'Unknown error'), 'error');
            }
        }
    }
};

/**
 * Schema-based form generator
 */
const SchemaForm = {
    generate: function(schema, formSchema, existingData) {
        if (!schema || schema.type !== 'object' || !schema.properties) {
            return '<p class="text-gray-500 text-sm">No schema defined for this entity type.</p>';
        }

        const properties = schema.properties;
        const required = schema.required || [];
        const fields = formSchema?.fields || {};
        const groups = formSchema?.groups || {};

        // Group fields
        const groupedFields = {};
        const ungroupedFields = [];

        Object.keys(properties).forEach(fieldName => {
            let assigned = false;

            for (const [groupName, groupConfig] of Object.entries(groups)) {
                if (groupConfig.fields && groupConfig.fields.includes(fieldName)) {
                    if (!groupedFields[groupName]) {
                        groupedFields[groupName] = { config: groupConfig, fields: [] };
                    }
                    groupedFields[groupName].fields.push(fieldName);
                    assigned = true;
                    break;
                }
            }

            if (!assigned) {
                ungroupedFields.push(fieldName);
            }
        });

        let html = '<div class="space-y-4">';

        // Render ungrouped fields first
        ungroupedFields.forEach(fieldName => {
            html += this.renderField(fieldName, properties[fieldName], fields[fieldName], required.includes(fieldName), existingData?.[fieldName]);
        });

        // Render grouped fields
        for (const [groupName, group] of Object.entries(groupedFields)) {
            const isCollapsible = group.config.collapsible !== false;
            const isExpanded = group.config.expanded !== false;

            html += `
                <div class="border rounded-lg overflow-hidden">
                    <div class="bg-gray-100 px-4 py-2 font-medium ${isCollapsible ? 'cursor-pointer' : ''}"
                         ${isCollapsible ? `onclick="$(this).next().toggleClass('hidden')"` : ''}>
                        ${group.config.label || groupName}
                        ${isCollapsible ? '<span class="float-right text-gray-400">▼</span>' : ''}
                    </div>
                    <div class="p-4 space-y-4 ${isCollapsible && !isExpanded ? 'hidden' : ''}">
            `;

            group.fields.forEach(fieldName => {
                html += this.renderField(fieldName, properties[fieldName], fields[fieldName], required.includes(fieldName), existingData?.[fieldName]);
            });

            html += '</div></div>';
        }

        html += '</div>';
        return html;
    },

    renderField: function(name, propSchema, fieldConfig, isRequired, value) {
        const label = fieldConfig?.label || this.formatLabel(name);
        const placeholder = fieldConfig?.placeholder || '';
        const widgetType = fieldConfig?.widget_type || this.inferWidgetType(propSchema);
        const requiredMark = isRequired ? ' *' : '';
        const dataType = propSchema.type || 'string';
        const valueStr = value !== undefined ? (typeof value === 'object' ? JSON.stringify(value, null, 2) : value) : (propSchema.default || '');

        let inputHtml = '';

        switch (widgetType) {
            case 'textarea':
                inputHtml = `<textarea data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2" rows="4" placeholder="${placeholder}">${valueStr}</textarea>`;
                break;

            case 'rich-text':
                const escapedValue = String(valueStr || '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#039;');
                return `
                    <div class="rich-text-field">
                        <label class="block text-sm font-medium text-gray-700 mb-1">${label}${requiredMark}</label>
                        <input type="hidden" data-field="${name}" data-type="${dataType}" data-rich-text="true" value="${escapedValue}">
                        <div id="quill-${name}" class="bg-white border rounded">${valueStr}</div>
                        ${propSchema.description ? `<p class="text-xs text-gray-500 mt-1">${propSchema.description}</p>` : ''}
                    </div>
                `;

            case 'number':
            case 'spinner':
                const min = fieldConfig?.min ?? propSchema.minimum ?? '';
                const max = fieldConfig?.max ?? propSchema.maximum ?? '';
                const step = fieldConfig?.step ?? (dataType === 'integer' ? 1 : 'any');
                inputHtml = `<input type="number" data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2" value="${valueStr}" placeholder="${placeholder}" ${min !== '' ? `min="${min}"` : ''} ${max !== '' ? `max="${max}"` : ''} step="${step}">`;
                break;

            case 'checkbox':
                const checked = value === true ? 'checked' : '';
                inputHtml = `<input type="checkbox" data-field="${name}" data-type="boolean" class="h-4 w-4" ${checked}>`;
                break;

            case 'select':
                const options = fieldConfig?.options || propSchema.enum || [];
                const optionsHtml = options.map(opt => {
                    const optValue = typeof opt === 'object' ? opt.value : opt;
                    const optLabel = typeof opt === 'object' ? opt.label : opt;
                    const selected = optValue === value ? 'selected' : '';
                    return `<option value="${optValue}" ${selected}>${optLabel}</option>`;
                }).join('');
                inputHtml = `<select data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2"><option value="">Select...</option>${optionsHtml}</select>`;
                break;

            case 'radio':
                const radioOptions = fieldConfig?.options || propSchema.enum || [];
                inputHtml = '<div class="space-y-2">' + radioOptions.map(opt => {
                    const optValue = typeof opt === 'object' ? opt.value : opt;
                    const optLabel = typeof opt === 'object' ? opt.label : opt;
                    const checked = optValue === value ? 'checked' : '';
                    return `<label class="flex items-center gap-2"><input type="radio" name="${name}" data-field="${name}" data-type="${dataType}" value="${optValue}" ${checked}> ${optLabel}</label>`;
                }).join('') + '</div>';
                break;

            case 'date':
                inputHtml = `<input type="date" data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2" value="${valueStr}">`;
                break;

            case 'datetime':
                inputHtml = `<input type="datetime-local" data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2" value="${valueStr}">`;
                break;

            case 'attachment':
                return AttachmentPicker.renderWidget(name, false, value, label, isRequired);

            case 'attachments':
                return AttachmentPicker.renderWidget(name, true, value, label, isRequired);

            case 'hidden':
                return `<input type="hidden" data-field="${name}" data-type="${dataType}" value="${valueStr}">`;

            default: // text
                inputHtml = `<input type="text" data-field="${name}" data-type="${dataType}" class="w-full border rounded px-3 py-2" value="${valueStr}" placeholder="${placeholder}">`;
        }

        return `
            <div>
                <label class="block text-sm font-medium text-gray-700 mb-1">${label}${requiredMark}</label>
                ${inputHtml}
                ${propSchema.description ? `<p class="text-xs text-gray-500 mt-1">${propSchema.description}</p>` : ''}
            </div>
        `;
    },

    formatLabel: function(name) {
        return name
            .replace(/_/g, ' ')
            .replace(/([A-Z])/g, ' $1')
            .replace(/^./, str => str.toUpperCase())
            .trim();
    },

    inferWidgetType: function(propSchema) {
        if (!propSchema) return 'text';

        if (propSchema.enum) return 'select';
        if (propSchema.type === 'boolean') return 'checkbox';
        if (propSchema.type === 'integer' || propSchema.type === 'number') return 'number';
        if (propSchema.type === 'array' || propSchema.type === 'object') return 'textarea';
        if (propSchema.format === 'date') return 'date';
        if (propSchema.format === 'date-time') return 'datetime';
        if (propSchema.maxLength && propSchema.maxLength > 200) return 'textarea';

        return 'text';
    }
};

$(document).ready(() => App.init());
