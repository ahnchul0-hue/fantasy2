# Plan 07: Set Up Docker Compose for Local Development

```yaml
wave: 4
depends_on: ["PLAN-02-rust-workspace", "PLAN-03-typescript-gateway", "PLAN-05-postgresql-schema", "PLAN-06-redis-configuration"]
files_modified:
  - docker-compose.yml
  - infra/docker/Dockerfile.backend
  - infra/docker/Dockerfile.gateway
autonomous: true
requirements: []
```

## Goal

Create Docker Compose configuration for local development that starts PostgreSQL 16, Redis 7, Rust backend, and TypeScript gateway. All services must communicate, health checks must pass, and database migrations must run on startup.

## must_haves

- `docker-compose.yml` with 4 services: postgres, redis, backend, gateway
- PostgreSQL 16 Alpine with health check and persistent volume
- Redis 7 Alpine with AOF persistence and health check
- Multi-stage Dockerfile for Rust backend with cargo-chef for dependency caching
- Multi-stage Dockerfile for TypeScript gateway
- Backend depends on postgres + redis being healthy before starting
- Gateway depends on backend being started and redis being healthy
- `docker-compose up` starts all services and they respond on their respective ports
- Health check endpoints respond: `localhost:8080/health` (backend) and `localhost:3000/health` (gateway)

## Tasks

<task id="07.1">
<title>Create docker-compose.yml</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 8: Docker Compose)
- /Users/ahnchul0/Downloads/saju/.env.example (environment variables reference)
</read_first>
<action>
Create `docker-compose.yml` at project root:

```yaml
version: "3.8"

services:
  postgres:
    image: postgres:16-alpine
    container_name: saju-postgres
    ports:
      - "5432:5432"
    environment:
      POSTGRES_DB: saju
      POSTGRES_USER: saju
      POSTGRES_PASSWORD: saju_dev
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U saju"]
      interval: 5s
      timeout: 5s
      retries: 5

  redis:
    image: redis:7-alpine
    container_name: saju-redis
    ports:
      - "6379:6379"
    command: redis-server --appendonly yes
    volumes:
      - redis_data:/data
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 5s
      timeout: 5s
      retries: 5

  backend:
    build:
      context: .  # Root context is intentional — Dockerfiles COPY from services/ paths
      dockerfile: infra/docker/Dockerfile.backend
    container_name: saju-backend
    ports:
      - "8080:8080"
    environment:
      DATABASE_URL: postgres://saju:saju_dev@postgres:5432/saju
      REDIS_URL: redis://redis:6379/1
      RUST_LOG: info
      BACKEND_HOST: 0.0.0.0
      BACKEND_PORT: 8080
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 10s
      timeout: 5s
      retries: 5
      start_period: 30s

  gateway:
    build:
      context: .
      dockerfile: infra/docker/Dockerfile.gateway
    container_name: saju-gateway
    ports:
      - "3000:3000"
    environment:
      RUST_BACKEND_URL: http://backend:8080
      REDIS_URL: redis://redis:6379/0
      NODE_ENV: development
      GATEWAY_PORT: 3000
    depends_on:
      backend:
        condition: service_started
      redis:
        condition: service_healthy

volumes:
  postgres_data:
  redis_data:
```
</action>
<acceptance_criteria>
- `test -f docker-compose.yml && echo "exists"` outputs "exists"
- `grep "postgres:16-alpine" docker-compose.yml` confirms PostgreSQL version
- `grep "redis:7-alpine" docker-compose.yml` confirms Redis version
- `grep "5432:5432" docker-compose.yml` confirms Postgres port mapping
- `grep "6379:6379" docker-compose.yml` confirms Redis port mapping
- `grep "8080:8080" docker-compose.yml` confirms backend port mapping
- `grep "3000:3000" docker-compose.yml` confirms gateway port mapping
- `grep "postgres_data" docker-compose.yml` confirms persistent volume
- `grep "redis_data" docker-compose.yml` confirms Redis persistence
- `grep "service_healthy" docker-compose.yml` confirms health check dependencies
- `grep "DATABASE_URL: postgres://saju:saju_dev@postgres:5432/saju" docker-compose.yml` confirms DB URL
- `grep "REDIS_URL: redis://redis:6379/1" docker-compose.yml` confirms backend Redis DB 1
- `grep "REDIS_URL: redis://redis:6379/0" docker-compose.yml` confirms gateway Redis DB 0
</acceptance_criteria>
</task>

<task id="07.2">
<title>Create Rust backend Dockerfile with multi-stage build</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/Cargo.toml (workspace config)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 8: Rust Dockerfile)
</read_first>
<action>
Create `infra/docker/Dockerfile.backend`:

```dockerfile
# Stage 1: Chef - Prepare dependency recipe
FROM rust:1.85-slim AS chef
RUN cargo install cargo-chef
WORKDIR /app

# Stage 2: Planner - Generate recipe from Cargo files
FROM chef AS planner
COPY services/backend/ .
RUN cargo chef prepare --recipe-path recipe.json

# Stage 3: Builder - Build dependencies (cached layer) then app
FROM chef AS builder

# Install system dependencies for sqlx
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY --from=planner /app/recipe.json recipe.json

# Build dependencies only (this layer is cached)
RUN cargo chef cook --release --recipe-path recipe.json

# Copy source and build the application
COPY services/backend/ .

# Enable sqlx offline mode (no DB needed during build)
ENV SQLX_OFFLINE=true

RUN cargo build --release --bin saju-api

# Stage 4: Runtime - Minimal runtime image
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/saju-api /app/saju-api
COPY --from=builder /app/migrations /app/migrations

EXPOSE 8080

CMD ["/app/saju-api"]
```

Note: The Dockerfile uses `SQLX_OFFLINE=true` to skip compile-time DB checks during Docker builds. The `.sqlx/` directory with offline metadata will be needed when compile-time checked queries are added in later phases.
</action>
<acceptance_criteria>
- `test -f infra/docker/Dockerfile.backend && echo "exists"` outputs "exists"
- `grep "cargo-chef" infra/docker/Dockerfile.backend` confirms cargo-chef usage
- `grep "cargo chef prepare" infra/docker/Dockerfile.backend` confirms recipe preparation
- `grep "cargo chef cook" infra/docker/Dockerfile.backend` confirms dependency caching
- `grep "cargo build --release --bin saju-api" infra/docker/Dockerfile.backend` confirms release build
- `grep "SQLX_OFFLINE=true" infra/docker/Dockerfile.backend` confirms offline mode
- `grep "debian:bookworm-slim" infra/docker/Dockerfile.backend` confirms slim runtime
- `grep "EXPOSE 8080" infra/docker/Dockerfile.backend` confirms port
- `grep "curl" infra/docker/Dockerfile.backend` confirms curl installed (for health checks)
</acceptance_criteria>
</task>

<task id="07.3">
<title>Create TypeScript gateway Dockerfile with multi-stage build</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify build script)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 8: TS Dockerfile)
</read_first>
<action>
Create `infra/docker/Dockerfile.gateway`:

```dockerfile
# Stage 1: Builder
FROM node:20-alpine AS builder

WORKDIR /app

# Copy package files for dependency caching
COPY services/gateway/package.json services/gateway/package-lock.json ./

# Install dependencies (deterministic install)
RUN npm ci

# Copy source and build
COPY services/gateway/ .
RUN npm run build

# Stage 2: Runtime
FROM node:20-alpine AS runtime

WORKDIR /app

# Copy only production artifacts
COPY --from=builder /app/package.json /app/package-lock.json ./
RUN npm ci --omit=dev

COPY --from=builder /app/dist ./dist

EXPOSE 3000

CMD ["node", "dist/index.js"]
```
</action>
<acceptance_criteria>
- `test -f infra/docker/Dockerfile.gateway && echo "exists"` outputs "exists"
- `grep "node:20-alpine" infra/docker/Dockerfile.gateway` confirms Node.js 20 base
- `grep "npm ci" infra/docker/Dockerfile.gateway` confirms deterministic installs
- `grep "npm run build" infra/docker/Dockerfile.gateway` confirms TypeScript compilation
- `grep "EXPOSE 3000" infra/docker/Dockerfile.gateway` confirms port
- `grep "dist/index.js" infra/docker/Dockerfile.gateway` confirms entry point
- `grep "npm ci --omit=dev" infra/docker/Dockerfile.gateway` confirms production-only deps in runtime
</acceptance_criteria>
</task>

<task id="07.4">
<title>Verify docker-compose up starts all services</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/docker-compose.yml (verify configuration)
</read_first>
<action>
Run from project root:

```bash
# Build and start all services
docker-compose up --build -d

# Wait for services to be healthy
sleep 30

# Verify PostgreSQL is running
docker-compose exec postgres pg_isready -U saju

# Verify Redis is running
docker-compose exec redis redis-cli ping

# Verify backend health
curl -s http://localhost:8080/health | grep '"status"'

# Verify gateway health
curl -s http://localhost:3000/health | grep '"status"'

# Check all containers are running
docker-compose ps

# Cleanup
docker-compose down
```

All commands must succeed. If any service fails to start, check logs with `docker-compose logs <service>` and fix configuration issues.
</action>
<acceptance_criteria>
- `docker-compose up --build -d` exits with code 0
- `docker-compose exec postgres pg_isready -U saju` outputs "accepting connections"
- `docker-compose exec redis redis-cli ping` outputs "PONG"
- `curl -s http://localhost:8080/health` returns JSON with `"status":"ok"`
- `curl -s http://localhost:3000/health` returns JSON with `"status":"ok"`
- `docker-compose ps` shows all 4 services in running state
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `docker-compose up -d` starts postgres, redis, backend, gateway
2. All health checks pass
3. Services communicate (backend connects to postgres + redis, gateway connects to redis)
4. `docker-compose down` cleanly stops all services

---
*Plan: 07-docker-compose*
*Phase: 01-project-infrastructure-database*
*Wave: 4*
