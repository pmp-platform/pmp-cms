import http from 'k6/http';
import { check, sleep, group } from 'k6';
import { Rate, Trend } from 'k6/metrics';

// Custom metrics
const errorRate = new Rate('errors');
const entityCreateTime = new Trend('entity_create_time');
const entityGetTime = new Trend('entity_get_time');
const entityListTime = new Trend('entity_list_time');
const entitySearchTime = new Trend('entity_search_time');

// Configuration
const BASE_URL = __ENV.BASE_URL || 'http://localhost:3000';
const TENANT_ID = __ENV.TENANT_ID || 'load-test-tenant';

// Test options
export const options = {
    scenarios: {
        // Smoke test - minimal load to verify functionality
        smoke: {
            executor: 'constant-vus',
            vus: 1,
            duration: '30s',
            tags: { scenario: 'smoke' },
            exec: 'mixedWorkload',
        },
        // Load test - normal expected load
        load: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: '1m', target: 20 },  // Ramp up
                { duration: '3m', target: 20 },  // Stay at 20
                { duration: '1m', target: 0 },   // Ramp down
            ],
            tags: { scenario: 'load' },
            exec: 'mixedWorkload',
            startTime: '35s', // Start after smoke
        },
        // Stress test - find breaking point
        stress: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: '2m', target: 50 },
                { duration: '3m', target: 50 },
                { duration: '2m', target: 100 },
                { duration: '3m', target: 100 },
                { duration: '2m', target: 0 },
            ],
            tags: { scenario: 'stress' },
            exec: 'mixedWorkload',
            startTime: '6m', // Start after load
        },
    },
    thresholds: {
        http_req_duration: ['p(95)<500', 'p(99)<1000'],
        http_req_failed: ['rate<0.01'],
        errors: ['rate<0.01'],
        entity_create_time: ['p(95)<300'],
        entity_get_time: ['p(95)<100'],
        entity_list_time: ['p(95)<200'],
    },
};

// Setup - runs once before all VUs
export function setup() {
    // Create tenant for load testing
    const tenantRes = http.post(
        `${BASE_URL}/api/v1/tenants`,
        JSON.stringify({
            name: 'Load Test Tenant',
            external_id: TENANT_ID,
        }),
        { headers: { 'Content-Type': 'application/json' } }
    );

    // Create entity type
    const entityTypeRes = http.post(
        `${BASE_URL}/api/v1/tenants/${TENANT_ID}/entity-types`,
        JSON.stringify({
            name: 'Load Test Article',
            external_id: 'load-test-article',
            schema: {
                type: 'object',
                properties: {
                    title: { type: 'string' },
                    content: { type: 'string' },
                    author: { type: 'string' },
                },
                required: ['title'],
            },
        }),
        { headers: { 'Content-Type': 'application/json' } }
    );

    let entityTypeId = null;
    if (entityTypeRes.status === 201) {
        entityTypeId = JSON.parse(entityTypeRes.body).id;
    } else if (entityTypeRes.status === 409) {
        // Already exists, fetch it
        const getRes = http.get(
            `${BASE_URL}/api/v1/tenants/${TENANT_ID}/entity-types`
        );
        const types = JSON.parse(getRes.body).data;
        const found = types.find(t => t.external_id === 'load-test-article');
        if (found) entityTypeId = found.id;
    }

    // Create user for auth tests
    const userRes = http.post(
        `${BASE_URL}/api/v1/tenants/${TENANT_ID}/roles`,
        JSON.stringify({
            name: 'Load Test Admin',
            external_id: 'load-test-admin',
            permissions: {
                entities: { create: true, read: true, update: true, delete: true },
            },
        }),
        { headers: { 'Content-Type': 'application/json' } }
    );

    let roleId = null;
    if (userRes.status === 201) {
        roleId = JSON.parse(userRes.body).id;
    }

    if (roleId) {
        http.post(
            `${BASE_URL}/api/v1/tenants/${TENANT_ID}/users`,
            JSON.stringify({
                email: 'loadtest@example.com',
                password: 'LoadTest123!',
                name: 'Load Test User',
                role_ids: [roleId],
            }),
            { headers: { 'Content-Type': 'application/json' } }
        );
    }

    return {
        tenantId: TENANT_ID,
        entityTypeId: entityTypeId,
    };
}

// Teardown - runs once after all VUs complete
export function teardown(data) {
    // Clean up test data
    http.del(`${BASE_URL}/api/v1/tenants/${data.tenantId}`);
}

// Mixed workload scenario
export function mixedWorkload(data) {
    const vuId = __VU;
    const iterId = __ITER;

    group('Health Check', () => {
        const res = http.get(`${BASE_URL}/api/v1/health`);
        check(res, { 'health check OK': (r) => r.status === 200 });
        errorRate.add(res.status !== 200);
    });

    group('Entity CRUD', () => {
        // Create entity
        const externalId = `load-test-entity-${vuId}-${iterId}-${Date.now()}`;
        const createRes = http.post(
            `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities`,
            JSON.stringify({
                entity_type_id: data.entityTypeId,
                external_id: externalId,
                data: {
                    title: `Load Test Article ${iterId}`,
                    content: 'This is test content for load testing.',
                    author: `VU ${vuId}`,
                },
                status: 'draft',
            }),
            { headers: { 'Content-Type': 'application/json' } }
        );

        entityCreateTime.add(createRes.timings.duration);
        const createOk = check(createRes, {
            'entity created': (r) => r.status === 201
        });
        errorRate.add(!createOk);

        if (createRes.status === 201) {
            const entityId = JSON.parse(createRes.body).id;

            // Read entity
            const getRes = http.get(
                `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities/${entityId}`
            );
            entityGetTime.add(getRes.timings.duration);
            check(getRes, { 'entity fetched': (r) => r.status === 200 });
            errorRate.add(getRes.status !== 200);

            // Update entity
            const updateRes = http.put(
                `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities/${entityId}`,
                JSON.stringify({
                    data: {
                        title: `Updated Article ${iterId}`,
                        content: 'Updated content.',
                        author: `VU ${vuId}`,
                    },
                    status: 'published',
                }),
                { headers: { 'Content-Type': 'application/json' } }
            );
            check(updateRes, { 'entity updated': (r) => r.status === 200 });
            errorRate.add(updateRes.status !== 200);

            // Delete entity
            const deleteRes = http.del(
                `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities/${entityId}`
            );
            check(deleteRes, { 'entity deleted': (r) => r.status === 204 });
            errorRate.add(deleteRes.status !== 204);
        }
    });

    group('Entity List', () => {
        const listRes = http.get(
            `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities?limit=20`
        );
        entityListTime.add(listRes.timings.duration);
        check(listRes, { 'list OK': (r) => r.status === 200 });
        errorRate.add(listRes.status !== 200);
    });

    group('Entity Search', () => {
        const searchRes = http.get(
            `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities?q=test`
        );
        entitySearchTime.add(searchRes.timings.duration);
        check(searchRes, { 'search OK': (r) => r.status === 200 });
        errorRate.add(searchRes.status !== 200);
    });

    sleep(0.5); // Think time
}

// Health check only scenario
export function healthCheck() {
    const res = http.get(`${BASE_URL}/api/v1/health`);
    check(res, { 'health OK': (r) => r.status === 200 });
    sleep(0.1);
}

// Auth flow scenario
export function authFlow(data) {
    group('Login', () => {
        const loginRes = http.post(
            `${BASE_URL}/api/auth/login`,
            JSON.stringify({
                tenant: data.tenantId,
                email: 'loadtest@example.com',
                password: 'LoadTest123!',
            }),
            { headers: { 'Content-Type': 'application/json' } }
        );

        if (loginRes.status === 200) {
            const token = JSON.parse(loginRes.body).access_token;

            // Make authenticated request
            const authRes = http.get(
                `${BASE_URL}/api/v1/tenants/${data.tenantId}/entities`,
                { headers: { Authorization: `Bearer ${token}` } }
            );
            check(authRes, { 'auth request OK': (r) => r.status === 200 });

            // Logout
            http.post(
                `${BASE_URL}/api/auth/logout`,
                null,
                { headers: { Authorization: `Bearer ${token}` } }
            );
        }
    });

    sleep(1);
}
