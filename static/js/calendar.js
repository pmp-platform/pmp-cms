/**
 * PMP-CMS Calendar View Component
 * Displays scheduled entities in a monthly calendar view
 */

const Calendar = {
    currentDate: new Date(),
    scheduledEntities: [],
    tenant: null,

    init: function(tenant) {
        this.tenant = tenant;
        this.currentDate = new Date();
    },

    render: function(containerId) {
        const container = $(containerId);

        if (!container.length) {
            return;
        }

        container.html(this.buildCalendarHtml());
        this.loadScheduledEntities();
    },

    buildCalendarHtml: function() {
        const year = this.currentDate.getFullYear();
        const month = this.currentDate.getMonth();
        const monthName = this.currentDate.toLocaleString('default', { month: 'long' });

        return `
            <div class="bg-white rounded-lg shadow">
                <div class="flex items-center justify-between p-4 border-b">
                    <button class="px-3 py-2 text-sm border rounded hover:bg-gray-50"
                        onclick="Calendar.prevMonth()">
                        &larr; Previous
                    </button>
                    <h3 class="text-lg font-semibold">${monthName} ${year}</h3>
                    <div class="flex gap-2">
                        <button class="px-3 py-2 text-sm border rounded hover:bg-gray-50"
                            onclick="Calendar.goToToday()">
                            Today
                        </button>
                        <button class="px-3 py-2 text-sm border rounded hover:bg-gray-50"
                            onclick="Calendar.nextMonth()">
                            Next &rarr;
                        </button>
                    </div>
                </div>
                <div class="p-4">
                    <div class="grid grid-cols-7 gap-1 mb-2">
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Sun</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Mon</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Tue</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Wed</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Thu</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Fri</div>
                        <div class="text-center text-sm font-medium text-gray-500 py-2">Sat</div>
                    </div>
                    <div id="calendar-days" class="grid grid-cols-7 gap-1">
                        ${this.buildDaysHtml()}
                    </div>
                </div>
                <div class="p-4 border-t">
                    <div class="flex gap-4 text-sm">
                        <span class="flex items-center">
                            <span class="w-3 h-3 rounded-full bg-green-500 mr-2"></span>
                            Publishing
                        </span>
                        <span class="flex items-center">
                            <span class="w-3 h-3 rounded-full bg-red-500 mr-2"></span>
                            Unpublishing
                        </span>
                    </div>
                </div>
            </div>
            <div id="calendar-day-details" class="mt-4 hidden">
                <div class="bg-white rounded-lg shadow p-4">
                    <h4 id="calendar-day-title" class="text-lg font-semibold mb-4"></h4>
                    <div id="calendar-day-entities"></div>
                </div>
            </div>
        `;
    },

    buildDaysHtml: function() {
        const year = this.currentDate.getFullYear();
        const month = this.currentDate.getMonth();
        const firstDay = new Date(year, month, 1);
        const lastDay = new Date(year, month + 1, 0);
        const startDayOfWeek = firstDay.getDay();
        const daysInMonth = lastDay.getDate();
        const today = new Date();
        let html = '';

        // Empty cells for days before the first of the month
        for (let i = 0; i < startDayOfWeek; i++) {
            html += '<div class="min-h-24 p-1 bg-gray-50 rounded"></div>';
        }

        // Day cells
        for (let day = 1; day <= daysInMonth; day++) {
            const date = new Date(year, month, day);
            const isToday = date.toDateString() === today.toDateString();
            const dateStr = this.formatDate(date);

            html += `
                <div class="min-h-24 p-1 border rounded hover:bg-gray-50 cursor-pointer ${isToday ? 'bg-blue-50 border-blue-300' : ''}"
                    onclick="Calendar.showDayDetails('${dateStr}')"
                    data-date="${dateStr}">
                    <div class="text-right text-sm ${isToday ? 'font-bold text-blue-600' : 'text-gray-700'}">${day}</div>
                    <div class="calendar-events mt-1" data-date="${dateStr}"></div>
                </div>
            `;
        }

        return html;
    },

    formatDate: function(date) {
        return date.toISOString().split('T')[0];
    },

    prevMonth: function() {
        this.currentDate.setMonth(this.currentDate.getMonth() - 1);
        this.render('#calendar-container');
    },

    nextMonth: function() {
        this.currentDate.setMonth(this.currentDate.getMonth() + 1);
        this.render('#calendar-container');
    },

    goToToday: function() {
        this.currentDate = new Date();
        this.render('#calendar-container');
    },

    loadScheduledEntities: async function() {
        if (!this.tenant) {
            return;
        }

        try {
            // Get scheduled entities (both scheduled and active with unpublish dates)
            const response = await API.entities.list(this.tenant, {
                include_scheduled: 'true',
                include_expired: 'false'
            });

            const entities = response.data || response;
            this.scheduledEntities = entities.filter(e => e.publish_at || e.unpublish_at);
            this.renderEvents();
        } catch (e) {
            console.error('Failed to load scheduled entities:', e);
        }
    },

    renderEvents: function() {
        // Clear all event indicators
        $('.calendar-events').empty();

        this.scheduledEntities.forEach(entity => {
            if (entity.publish_at) {
                const pubDate = entity.publish_at.split('T')[0];
                this.addEventIndicator(pubDate, entity, 'publish');
            }

            if (entity.unpublish_at) {
                const unpubDate = entity.unpublish_at.split('T')[0];
                this.addEventIndicator(unpubDate, entity, 'unpublish');
            }
        });
    },

    addEventIndicator: function(dateStr, entity, type) {
        const container = $(`.calendar-events[data-date="${dateStr}"]`);

        if (!container.length) {
            return;
        }

        const color = type === 'publish' ? 'bg-green-500' : 'bg-red-500';
        const title = type === 'publish' ? 'Publishes' : 'Unpublishes';

        container.append(`
            <div class="flex items-center gap-1 text-xs truncate" title="${title}: ${entity.external_id}">
                <span class="w-2 h-2 rounded-full ${color} flex-shrink-0"></span>
                <span class="truncate">${entity.external_id}</span>
            </div>
        `);
    },

    showDayDetails: function(dateStr) {
        const date = new Date(dateStr);
        const displayDate = date.toLocaleDateString('default', {
            weekday: 'long',
            year: 'numeric',
            month: 'long',
            day: 'numeric'
        });

        const publishing = [];
        const unpublishing = [];

        this.scheduledEntities.forEach(entity => {
            if (entity.publish_at && entity.publish_at.startsWith(dateStr)) {
                publishing.push(entity);
            }

            if (entity.unpublish_at && entity.unpublish_at.startsWith(dateStr)) {
                unpublishing.push(entity);
            }
        });

        if (publishing.length === 0 && unpublishing.length === 0) {
            $('#calendar-day-details').addClass('hidden');
            return;
        }

        $('#calendar-day-title').text(displayDate);

        let html = '';

        if (publishing.length > 0) {
            html += '<div class="mb-4"><h5 class="font-medium text-green-700 mb-2">Publishing</h5><ul class="space-y-2">';
            publishing.forEach(entity => {
                const time = new Date(entity.publish_at).toLocaleTimeString();
                html += `
                    <li class="flex items-center justify-between p-2 bg-green-50 rounded">
                        <div>
                            <span class="font-medium">${entity.external_id}</span>
                            <span class="text-sm text-gray-500 ml-2">at ${time}</span>
                        </div>
                        <button class="text-blue-600 hover:text-blue-800 text-sm"
                            onclick="App.navigateToSection('entities'); App.editItem('${entity.id}');">
                            Edit
                        </button>
                    </li>
                `;
            });
            html += '</ul></div>';
        }

        if (unpublishing.length > 0) {
            html += '<div><h5 class="font-medium text-red-700 mb-2">Unpublishing</h5><ul class="space-y-2">';
            unpublishing.forEach(entity => {
                const time = new Date(entity.unpublish_at).toLocaleTimeString();
                html += `
                    <li class="flex items-center justify-between p-2 bg-red-50 rounded">
                        <div>
                            <span class="font-medium">${entity.external_id}</span>
                            <span class="text-sm text-gray-500 ml-2">at ${time}</span>
                        </div>
                        <button class="text-blue-600 hover:text-blue-800 text-sm"
                            onclick="App.navigateToSection('entities'); App.editItem('${entity.id}');">
                            Edit
                        </button>
                    </li>
                `;
            });
            html += '</ul></div>';
        }

        $('#calendar-day-entities').html(html);
        $('#calendar-day-details').removeClass('hidden');
    }
};
