import http from 'k6/http';
import { check, sleep } from 'k6';
import { Trend, Counter } from 'k6/metrics';
import { textSummary } from 'https://jslib.k6.io/k6-summary/0.0.1/index.js';

// Endpoint benchmark test
// Usage: k6 run --env ENDPOINT=health tests/load/benchmark.js

const BASE_URL = __ENV.BASE_URL || 'http://localhost:3000';
const ENDPOINT = __ENV.ENDPOINT || 'health';
const TENANT_ID = __ENV.TENANT_ID || 'benchmark-tenant';

const responseTime = new Trend('response_time');
const successCount = new Counter('success_count');
const failCount = new Counter('fail_count');

export const options = {
    scenarios: {
        constant_rate: {
            executor: 'constant-arrival-rate',
            rate: 100,           // 100 requests per second
            timeUnit: '1s',
            duration: '1m',
            preAllocatedVUs: 50,
            maxVUs: 100,
        },
    },
    thresholds: {
        response_time: ['p(50)<50', 'p(95)<200', 'p(99)<500'],
        http_req_failed: ['rate<0.01'],
    },
};

// Endpoint configurations
const endpoints = {
    health: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/health`,
    },
    storages: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/storages`,
    },
    tenants_list: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/tenants`,
    },
    entities_list: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/tenants/${TENANT_ID}/entities`,
    },
    entities_search: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/tenants/${TENANT_ID}/entities?q=test`,
    },
    categories_list: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/tenants/${TENANT_ID}/categories`,
    },
    tags_list: {
        method: 'GET',
        url: `${BASE_URL}/api/v1/tenants/${TENANT_ID}/tags`,
    },
};

export function setup() {
    // Create benchmark tenant if testing tenant-scoped endpoints
    if (ENDPOINT !== 'health' && ENDPOINT !== 'storages' && ENDPOINT !== 'tenants_list') {
        http.post(
            `${BASE_URL}/api/v1/tenants`,
            JSON.stringify({
                name: 'Benchmark Tenant',
                external_id: TENANT_ID,
            }),
            { headers: { 'Content-Type': 'application/json' } }
        );
    }
    return { endpoint: endpoints[ENDPOINT] || endpoints.health };
}

export function teardown() {
    if (ENDPOINT !== 'health' && ENDPOINT !== 'storages' && ENDPOINT !== 'tenants_list') {
        http.del(`${BASE_URL}/api/v1/tenants/${TENANT_ID}`);
    }
}

export default function (data) {
    const endpoint = data.endpoint;
    let res;

    if (endpoint.method === 'GET') {
        res = http.get(endpoint.url);
    } else if (endpoint.method === 'POST') {
        res = http.post(endpoint.url, endpoint.body, {
            headers: { 'Content-Type': 'application/json' },
        });
    }

    responseTime.add(res.timings.duration);

    const success = check(res, {
        'status is 2xx': (r) => r.status >= 200 && r.status < 300,
    });

    if (success) {
        successCount.add(1);
    } else {
        failCount.add(1);
    }
}

export function handleSummary(data) {
    const p50 = data.metrics.response_time?.values['p(50)'] || 0;
    const p95 = data.metrics.response_time?.values['p(95)'] || 0;
    const p99 = data.metrics.response_time?.values['p(99)'] || 0;
    const rps = data.metrics.http_reqs?.values.rate || 0;
    const success = data.metrics.success_count?.values.count || 0;
    const fail = data.metrics.fail_count?.values.count || 0;

    console.log('\n=== Benchmark Results ===');
    console.log(`Endpoint: ${ENDPOINT}`);
    console.log(`Requests/sec: ${rps.toFixed(2)}`);
    console.log(`Success: ${success}, Failed: ${fail}`);
    console.log(`Response time p50: ${p50.toFixed(2)}ms`);
    console.log(`Response time p95: ${p95.toFixed(2)}ms`);
    console.log(`Response time p99: ${p99.toFixed(2)}ms`);
    console.log('=========================\n');

    return {
        stdout: textSummary(data, { indent: ' ', enableColors: true }),
    };
}
