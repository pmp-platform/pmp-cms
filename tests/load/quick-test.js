import http from 'k6/http';
import { check, sleep } from 'k6';
import { Trend } from 'k6/metrics';

// Quick load test for development iteration
// Usage: k6 run tests/load/quick-test.js

const BASE_URL = __ENV.BASE_URL || 'http://localhost:3000';

const healthTime = new Trend('health_time');
const listTime = new Trend('list_time');

export const options = {
    vus: 10,
    duration: '30s',
    thresholds: {
        http_req_duration: ['p(95)<200'],
        http_req_failed: ['rate<0.01'],
    },
};

export default function () {
    // Health check
    const healthRes = http.get(`${BASE_URL}/api/v1/health`);
    healthTime.add(healthRes.timings.duration);
    check(healthRes, { 'health OK': (r) => r.status === 200 });

    // Storage health
    const storageRes = http.get(`${BASE_URL}/api/v1/storages/health`);
    check(storageRes, { 'storage health OK': (r) => r.status === 200 });

    // Tenants list
    const tenantsRes = http.get(`${BASE_URL}/api/v1/tenants`);
    listTime.add(tenantsRes.timings.duration);
    check(tenantsRes, { 'tenants list OK': (r) => r.status === 200 });

    sleep(0.1);
}
