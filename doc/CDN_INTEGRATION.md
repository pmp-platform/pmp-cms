# CDN Integration Guide

This guide explains how to integrate PMP-CMS with CDN providers for optimal content delivery.

## Overview

PMP-CMS provides built-in support for CDN integration through:
- **Public API endpoints** - No authentication required for read-only content
- **Cache headers** - ETag, Cache-Control, CDN-Cache-Control
- **Cache tags** - Surrogate-Key (Fastly/Varnish), Cache-Tag (CloudFlare)
- **Cache invalidation API** - Programmatic purge support
- **Compression** - Gzip and Brotli support

## Public API Endpoints

Public endpoints are available at `/api/v1/public/tenants/:tenant/...`:

| Endpoint | Description |
|----------|-------------|
| `GET /entities` | List published entities |
| `GET /entities/:id` | Get single entity |
| `GET /categories` | List categories |
| `GET /categories/:id` | Get single category |
| `GET /tags` | List tags |
| `GET /tags/:id` | Get single tag |
| `GET /attachments/:id/download` | Download attachment |
| `GET /views/:id/output` | Get view output |

### Requirements
- Environment must have `is_public: true`
- Entities must have `status: published`
- Content must not be scheduled or expired

### Query Parameters
- `?environment=<external_id>` - Filter by specific public environment
- `?page=N&per_page=N` - Pagination
- `?q=<search>` - Full-text search (entities)
- `?category_ids=id1,id2` - Category filter (entities)

## Cache Headers

### Response Headers

| Header | Description | Example |
|--------|-------------|---------|
| `ETag` | Content hash for conditional requests | `"abc123"` |
| `Cache-Control` | Browser cache directive | `public, max-age=300` |
| `CDN-Cache-Control` | CDN-specific cache directive | `public, max-age=3600, stale-while-revalidate=86400` |
| `Surrogate-Key` | Fastly/Varnish cache tags | `tenant:demo entities:all entity:uuid` |
| `Cache-Tag` | CloudFlare cache tags | `tenant:demo,entities:all,entity:uuid` |
| `Vary` | Cache key variations | `Accept, Accept-Encoding, Authorization` |

### Conditional Requests

Use `If-None-Match` header with the ETag value:

```bash
# First request - get ETag
curl -I http://localhost:3000/api/v1/public/tenants/demo/entities
# ETag: "abc123"

# Subsequent request - conditional
curl -H "If-None-Match: \"abc123\"" \
     http://localhost:3000/api/v1/public/tenants/demo/entities
# Returns 304 Not Modified if unchanged
```

## Cache Invalidation

### Single Key Invalidation

```bash
curl -X POST http://localhost:3000/api/v1/cdn/invalidate \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{
    "keys": ["tenant:demo", "entities:all"],
    "clear_internal": true
  }'
```

Response:
```json
{
  "invalidated_keys": ["tenant:demo", "entities:all"],
  "internal_entries_cleared": 5,
  "surrogate_key": "tenant:demo entities:all",
  "cache_tag": "tenant:demo,entities:all"
}
```

### Batch Invalidation

```bash
curl -X POST http://localhost:3000/api/v1/cdn/batch-invalidate \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{
    "tenant": "demo",
    "resources": ["entities", "categories"],
    "resource_ids": ["uuid1", "uuid2"]
  }'
```

## CDN Provider Setup

### Fastly

1. **Configure origin**
   ```
   Origin: your-pmp-cms-server.com
   Port: 443
   ```

2. **Configure caching**
   - Use `Surrogate-Key` header for cache tags
   - Enable `stale-while-revalidate` support

3. **Purge API integration**
   ```bash
   curl -X POST https://api.fastly.com/service/<service_id>/purge \
     -H "Fastly-Key: <api_key>" \
     -H "Surrogate-Key: tenant:demo entities:all"
   ```

### CloudFlare

1. **Configure origin**
   - Add your server as origin
   - Enable SSL/TLS

2. **Configure caching**
   - Cache Level: Standard
   - Browser Cache TTL: Respect Existing Headers
   - Edge Cache TTL: Use CDN-Cache-Control header

3. **Purge API integration**
   ```bash
   curl -X POST https://api.cloudflare.com/client/v4/zones/<zone_id>/purge_cache \
     -H "Authorization: Bearer <token>" \
     -H "Content-Type: application/json" \
     -d '{"tags": ["tenant:demo", "entities:all"]}'
   ```

### Varnish

VCL configuration:
```vcl
sub vcl_backend_response {
    # Parse Surrogate-Key header
    if (beresp.http.Surrogate-Key) {
        set beresp.http.xkey = beresp.http.Surrogate-Key;
    }

    # Use CDN-Cache-Control for TTL
    if (beresp.http.CDN-Cache-Control) {
        set beresp.ttl = std.duration(
            regsub(beresp.http.CDN-Cache-Control, ".*max-age=([0-9]+).*", "\1s"),
            3600s
        );
    }
}

sub vcl_deliver {
    # Remove internal headers
    unset resp.http.Surrogate-Key;
    unset resp.http.CDN-Cache-Control;
}
```

Purge command:
```bash
curl -X PURGE http://varnish-server.com/api/v1/public/tenants/demo/entities \
  -H "xkey-purge: tenant:demo entities:all"
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PUBLIC_RATE_LIMIT_RPS` | 50 | Public API rate limit (requests/second) |
| `PUBLIC_RATE_LIMIT_BURST` | 25 | Public API burst size |
| `URL_SIGNING_SECRET` | JWT_SECRET | Secret for signed URLs |
| `URL_SIGNING_EXPIRES_SECS` | 3600 | Default signed URL expiration |
| `URL_SIGNING_REQUIRED` | false | Require signed URLs for attachments |

## Best Practices

1. **Enable public environments selectively**
   - Only mark production environments as `is_public: true`
   - Keep staging/dev environments private

2. **Use appropriate cache TTLs**
   - List endpoints: shorter TTL (5-15 minutes)
   - Single resource: medium TTL (1 hour)
   - Attachments: long TTL (immutable content)

3. **Implement cache invalidation**
   - Invalidate on content updates via webhooks
   - Use batch invalidation for bulk updates
   - Consider soft purges (stale-while-revalidate)

4. **Monitor cache performance**
   - Track cache hit ratios
   - Monitor invalidation frequency
   - Optimize cache tags granularity

## Webhook Integration

Configure webhooks to automatically invalidate CDN cache:

```json
{
  "name": "CDN Invalidation",
  "url": "https://your-cdn-purge-endpoint.com/purge",
  "events": ["entity.*", "category.*"],
  "headers": {
    "Authorization": "Bearer <cdn_api_key>"
  }
}
```

Map webhook events to cache keys:
- `entity.created` → `entities:all`
- `entity.updated` → `entities:all`, `entity:<id>`
- `entity.deleted` → `entities:all`, `entity:<id>`
