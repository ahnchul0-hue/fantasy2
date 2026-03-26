# Plan 06: Configure Redis

```yaml
wave: 3
depends_on: ["PLAN-01-monorepo-structure"]
files_modified:
  - services/gateway/src/lib/redis.ts
  - services/backend/crates/saju-common/src/redis.rs
  - services/backend/crates/saju-common/src/lib.rs
autonomous: true
requirements: []
```

## Goal

Configure Redis connectivity in both the TypeScript gateway and Rust backend. Redis 7+ will serve four use cases (D-11): session cache, usage counters, fortune cache, and rate limiting. Phase 1 delivers connectivity and health check -- actual data usage starts in Phase 2+.

## must_haves

- Redis client configuration in TypeScript gateway (ioredis)
- Redis client configuration in Rust backend (redis crate with connection-manager)
- Separate logical databases: DB 0 for gateway, DB 1 for backend
- Redis connectivity test (ping/pong) integrated into health check endpoints
- Redis connection gracefully handles unavailability (does not crash the server)

## Tasks

<task id="06.1">
<title>Create Redis client module in TypeScript gateway</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/src/index.ts (current entry point)
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify ioredis dependency)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 7: Redis Configuration)
</read_first>
<action>
Create `services/gateway/src/lib/redis.ts`:

```typescript
import Redis from "ioredis";
import { logger } from "../middleware/logger.js";

let redisClient: Redis | null = null;

export function getRedisClient(): Redis {
  if (!redisClient) {
    const redisUrl = process.env.REDIS_URL || "redis://localhost:6379/0";

    redisClient = new Redis(redisUrl, {
      maxRetriesPerRequest: 3,
      retryStrategy(times) {
        if (times > 3) {
          logger.warn("Redis connection failed after 3 retries");
          return null; // Stop retrying
        }
        return Math.min(times * 200, 2000);
      },
      lazyConnect: true,
    });

    redisClient.on("connect", () => {
      logger.info("Redis connected (gateway, DB 0)");
    });

    redisClient.on("error", (err) => {
      logger.error({ err: err.message }, "Redis connection error");
    });
  }

  return redisClient;
}

export async function checkRedisHealth(): Promise<boolean> {
  try {
    const client = getRedisClient();
    const result = await client.ping();
    return result === "PONG";
  } catch {
    return false;
  }
}

export async function closeRedis(): Promise<void> {
  if (redisClient) {
    await redisClient.quit();
    redisClient = null;
  }
}
```

Update `services/gateway/src/routes/health.ts` to include Redis health:

```typescript
import { Hono } from "hono";
import { checkRedisHealth } from "../lib/redis.js";

const health = new Hono();

health.get("/health", async (c) => {
  const redisHealthy = await checkRedisHealth();

  return c.json({
    status: "ok",
    version: "0.1.0",
    timestamp: new Date().toISOString(),
    services: {
      redis: redisHealthy ? "connected" : "disconnected",
    },
  });
});

export default health;
```
</action>
<acceptance_criteria>
- `test -f services/gateway/src/lib/redis.ts && echo "exists"` outputs "exists"
- `grep "getRedisClient" services/gateway/src/lib/redis.ts` confirms client function
- `grep "checkRedisHealth" services/gateway/src/lib/redis.ts` confirms health check function
- `grep "redis://localhost:6379/0" services/gateway/src/lib/redis.ts` confirms DB 0 for gateway
- `grep "lazyConnect: true" services/gateway/src/lib/redis.ts` confirms lazy connection
- `grep "checkRedisHealth" services/gateway/src/routes/health.ts` confirms health integration
- `grep '"redis"' services/gateway/src/routes/health.ts` confirms redis in health response
</acceptance_criteria>
</task>

<task id="06.2">
<title>Create Redis client module in Rust backend</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/crates/saju-common/src/lib.rs (current modules)
- /Users/ahnchul0/Downloads/saju/services/backend/crates/saju-common/Cargo.toml (verify redis dependency)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 7: Redis Configuration)
</read_first>
<action>
Add the `redis` module to `services/backend/crates/saju-common/src/lib.rs`:

```rust
pub mod config;
pub mod error;
pub mod redis;
pub mod types;

pub use config::AppConfig;
pub use error::AppError;
pub use redis::RedisPool;
```

Create `services/backend/crates/saju-common/src/redis.rs`:

```rust
use redis::aio::ConnectionManager;
use redis::Client;
use tracing;

/// Redis connection pool wrapper using connection-manager
#[derive(Clone)]
pub struct RedisPool {
    conn: ConnectionManager,
}

impl RedisPool {
    /// Create a new Redis pool from URL
    /// Default URL: redis://localhost:6379/1 (DB 1 for backend)
    pub async fn new(redis_url: &str) -> Result<Self, redis::RedisError> {
        let client = Client::open(redis_url)?;
        let conn = ConnectionManager::new(client).await?;
        tracing::info!("Redis connected (backend, DB 1)");
        Ok(Self { conn })
    }

    /// Get a reference to the connection manager
    pub fn connection(&self) -> ConnectionManager {
        self.conn.clone()
    }

    /// Health check - send PING and expect PONG
    pub async fn health_check(&self) -> bool {
        let mut conn = self.conn.clone();
        match redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
        {
            Ok(response) => response == "PONG",
            Err(e) => {
                tracing::warn!("Redis health check failed: {}", e);
                false
            }
        }
    }
}
```

Verify `services/backend/crates/saju-common/Cargo.toml` already includes:
```toml
redis = { workspace = true }
```

If not present, add it to the `[dependencies]` section.
</action>
<acceptance_criteria>
- `test -f services/backend/crates/saju-common/src/redis.rs && echo "exists"` outputs "exists"
- `grep "pub mod redis" services/backend/crates/saju-common/src/lib.rs` confirms module declaration
- `grep "pub use redis::RedisPool" services/backend/crates/saju-common/src/lib.rs` confirms re-export
- `grep "RedisPool" services/backend/crates/saju-common/src/redis.rs` confirms struct
- `grep "health_check" services/backend/crates/saju-common/src/redis.rs` confirms health method
- `grep "redis://localhost:6379/1" services/backend/crates/saju-common/src/redis.rs` confirms DB 1 for backend (in doc comment or default)
- `grep "ConnectionManager" services/backend/crates/saju-common/src/redis.rs` confirms connection manager usage
</acceptance_criteria>
</task>

<task id="06.3">
<title>Verify Redis modules compile and gateway tests still pass</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/crates/saju-common/src/lib.rs (verify all modules)
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify test script)
</read_first>
<action>
First, update `services/gateway/src/__tests__/health.test.ts` to handle the Redis-aware health response:

```typescript
import { describe, it, expect } from "vitest";
import app from "../index.js";

describe("Health Check", () => {
  it("GET /health returns 200 with status ok", async () => {
    const res = await app.request("/health");
    expect(res.status).toBe(200);

    const body = await res.json();
    expect(body.status).toBe("ok");
    expect(body.version).toBe("0.1.0");
    expect(body.timestamp).toBeDefined();
    // Redis may be disconnected in test environment — that's expected
    expect(body.services).toBeDefined();
    expect(body.services.redis).toMatch(/^(connected|disconnected)$/);
  });
});
```

Then run the following to verify everything compiles and tests pass:

```bash
# Rust workspace still builds
cd services/backend && cargo build --workspace
cd services/backend && cargo clippy --all-targets -- -D warnings

# Gateway still builds and tests pass
cd services/gateway && npm run build
cd services/gateway && npm test
```
</action>
<acceptance_criteria>
- `cd services/backend && cargo build --workspace` exits with code 0
- `cd services/backend && cargo clippy --all-targets -- -D warnings` exits with code 0
- `cd services/gateway && npm run build` exits with code 0
- `cd services/gateway && npm test` exits with code 0
- `grep "services.redis" services/gateway/src/__tests__/health.test.ts` confirms updated test checks Redis status
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. Redis client module exists in both gateway (ioredis) and backend (redis crate)
2. Gateway uses Redis DB 0, backend uses Redis DB 1
3. Both applications compile without errors
4. Health check endpoints include Redis connectivity status
5. Applications start gracefully even when Redis is unavailable

---
*Plan: 06-redis-configuration*
*Phase: 01-project-infrastructure-database*
*Wave: 3*
