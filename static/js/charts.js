/**
 * Dashboard Charts Component
 * Provides chart visualizations for the dashboard using Chart.js
 */

const DashboardCharts = {
    charts: {},

    /**
     * Initialize charts
     */
    init: function() {
        // Charts will be initialized when dashboard is rendered
    },

    /**
     * Destroy all existing charts
     */
    destroyAll: function() {
        Object.values(this.charts).forEach(chart => {
            if (chart) {
                chart.destroy();
            }
        });
        this.charts = {};
    },

    /**
     * Create status distribution chart (doughnut)
     */
    createStatusChart: function(containerId, data) {
        const ctx = document.getElementById(containerId);

        if (!ctx) return null;

        // Destroy existing chart if any
        if (this.charts[containerId]) {
            this.charts[containerId].destroy();
        }

        const statusCounts = this.countByStatus(data);

        this.charts[containerId] = new Chart(ctx, {
            type: 'doughnut',
            data: {
                labels: ['Draft', 'Published', 'Archived'],
                datasets: [{
                    data: [
                        statusCounts.draft || 0,
                        statusCounts.published || 0,
                        statusCounts.archived || 0
                    ],
                    backgroundColor: [
                        'rgba(156, 163, 175, 0.8)',
                        'rgba(34, 197, 94, 0.8)',
                        'rgba(234, 179, 8, 0.8)'
                    ],
                    borderColor: [
                        'rgba(156, 163, 175, 1)',
                        'rgba(34, 197, 94, 1)',
                        'rgba(234, 179, 8, 1)'
                    ],
                    borderWidth: 1
                }]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    legend: {
                        position: 'bottom',
                        labels: {
                            padding: 15,
                            usePointStyle: true
                        }
                    },
                    title: {
                        display: true,
                        text: 'Entities by Status',
                        font: { size: 14, weight: 'bold' }
                    }
                }
            }
        });

        return this.charts[containerId];
    },

    /**
     * Create entities by type chart (bar)
     */
    createTypeChart: function(containerId, entities, entityTypes) {
        const ctx = document.getElementById(containerId);

        if (!ctx) return null;

        // Destroy existing chart if any
        if (this.charts[containerId]) {
            this.charts[containerId].destroy();
        }

        // Count entities by type
        const typeMap = {};
        entityTypes.forEach(t => { typeMap[t.id] = t.name; });

        const typeCounts = {};
        entities.forEach(e => {
            const typeName = typeMap[e.entity_type_id] || 'Unknown';

            if (!typeCounts[typeName]) {
                typeCounts[typeName] = 0;
            }
            typeCounts[typeName]++;
        });

        const sortedTypes = Object.entries(typeCounts)
            .sort((a, b) => b[1] - a[1])
            .slice(0, 5);

        this.charts[containerId] = new Chart(ctx, {
            type: 'bar',
            data: {
                labels: sortedTypes.map(t => t[0]),
                datasets: [{
                    label: 'Entities',
                    data: sortedTypes.map(t => t[1]),
                    backgroundColor: 'rgba(59, 130, 246, 0.8)',
                    borderColor: 'rgba(59, 130, 246, 1)',
                    borderWidth: 1
                }]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                indexAxis: 'y',
                plugins: {
                    legend: { display: false },
                    title: {
                        display: true,
                        text: 'Entities by Type',
                        font: { size: 14, weight: 'bold' }
                    }
                },
                scales: {
                    x: {
                        beginAtZero: true,
                        ticks: { stepSize: 1 }
                    }
                }
            }
        });

        return this.charts[containerId];
    },

    /**
     * Create schedule status chart (doughnut)
     */
    createScheduleChart: function(containerId, data) {
        const ctx = document.getElementById(containerId);

        if (!ctx) return null;

        // Destroy existing chart if any
        if (this.charts[containerId]) {
            this.charts[containerId].destroy();
        }

        const scheduleCounts = this.countBySchedule(data);

        this.charts[containerId] = new Chart(ctx, {
            type: 'doughnut',
            data: {
                labels: ['No Schedule', 'Scheduled', 'Active', 'Expired'],
                datasets: [{
                    data: [
                        scheduleCounts.none || 0,
                        scheduleCounts.scheduled || 0,
                        scheduleCounts.published || 0,
                        scheduleCounts.expired || 0
                    ],
                    backgroundColor: [
                        'rgba(156, 163, 175, 0.8)',
                        'rgba(59, 130, 246, 0.8)',
                        'rgba(34, 197, 94, 0.8)',
                        'rgba(239, 68, 68, 0.8)'
                    ],
                    borderColor: [
                        'rgba(156, 163, 175, 1)',
                        'rgba(59, 130, 246, 1)',
                        'rgba(34, 197, 94, 1)',
                        'rgba(239, 68, 68, 1)'
                    ],
                    borderWidth: 1
                }]
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    legend: {
                        position: 'bottom',
                        labels: {
                            padding: 15,
                            usePointStyle: true
                        }
                    },
                    title: {
                        display: true,
                        text: 'Schedule Status',
                        font: { size: 14, weight: 'bold' }
                    }
                }
            }
        });

        return this.charts[containerId];
    },

    /**
     * Count entities by status
     */
    countByStatus: function(entities) {
        const counts = { draft: 0, published: 0, archived: 0 };

        entities.forEach(e => {
            const status = e.status || 'draft';

            if (counts.hasOwnProperty(status)) {
                counts[status]++;
            }
        });

        return counts;
    },

    /**
     * Count entities by schedule status
     */
    countBySchedule: function(entities) {
        const counts = { none: 0, scheduled: 0, published: 0, expired: 0 };

        entities.forEach(e => {
            const status = e.scheduled_status || 'none';

            if (counts.hasOwnProperty(status)) {
                counts[status]++;
            }
        });

        return counts;
    }
};

// Initialize when document is ready
$(document).ready(() => DashboardCharts.init());
