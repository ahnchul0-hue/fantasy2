# Plan 01: Initialize Monorepo Directory Structure

```yaml
wave: 1
depends_on: []
files_modified:
  - .gitignore
  - .editorconfig
  - apps/mobile/.gitkeep
  - services/gateway/.gitkeep
  - services/backend/.gitkeep
  - infra/docker/.gitkeep
  - infra/k8s/.gitkeep
  - docs/api/.gitkeep
  - docs/saju/.gitkeep
autonomous: true
requirements: []
```

## Goal

Create the top-level monorepo directory structure per decision D-01, with root-level tooling files (.gitignore, .editorconfig, pre-commit config). This is the foundation all other plans build upon.

## must_haves

- Directory structure matches D-01: `apps/mobile/`, `services/gateway/`, `services/backend/`, `infra/docker/`, `infra/k8s/`, `docs/api/`, `docs/saju/`
- `.gitignore` covers Rust, Node.js, Flutter, and IDE files
- `.editorconfig` establishes consistent formatting across all three languages
- Root directories exist and are trackable by git

## Tasks

<task id="01.1">
<title>Create monorepo directory tree</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 2: Monorepo Structure)
</read_first>
<action>
Create the following directories with .gitkeep files to make them trackable:

```
saju/
├── apps/
│   └── mobile/
├── services/
│   ├── gateway/
│   └── backend/
│       ├── crates/
│       │   ├── saju-common/
│       │   ├── saju-api/
│       │   ├── saju-engine/
│       │   ├── saju-user/
│       │   ├── saju-subscription/
│       │   ├── saju-ab/
│       │   └── saju-image/
│       └── migrations/
├── infra/
│   ├── docker/
│   └── k8s/
├── docs/
│   ├── api/
│   └── saju/
└── .github/
    └── workflows/
```

Run:
```bash
mkdir -p apps/mobile services/gateway services/backend/crates/{saju-common,saju-api,saju-engine,saju-user,saju-subscription,saju-ab,saju-image} services/backend/migrations infra/docker infra/k8s docs/api docs/saju .github/workflows
```

Place `.gitkeep` files in all leaf directories that would otherwise be empty.
</action>
<acceptance_criteria>
- `ls apps/mobile` succeeds (directory exists)
- `ls services/gateway` succeeds
- `ls services/backend/crates/saju-common` succeeds
- `ls services/backend/crates/saju-api` succeeds
- `ls services/backend/crates/saju-engine` succeeds
- `ls services/backend/crates/saju-user` succeeds
- `ls services/backend/crates/saju-subscription` succeeds
- `ls services/backend/crates/saju-ab` succeeds
- `ls services/backend/crates/saju-image` succeeds
- `ls services/backend/migrations` succeeds
- `ls infra/docker` succeeds
- `ls infra/k8s` succeeds
- `ls docs/api` succeeds
- `ls docs/saju` succeeds
- `ls .github/workflows` succeeds
</acceptance_criteria>
</task>

<task id="01.2">
<title>Create .gitignore for Rust + Node.js + Flutter + IDE</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.gitignore (if exists, to check current state)
</read_first>
<action>
Create `.gitignore` at project root with the following content:

```gitignore
# Rust
/target/
**/target/
**/*.rs.bk
Cargo.lock
!services/backend/Cargo.lock

# Node.js
node_modules/
dist/
.env
.env.local
.env.*.local
npm-debug.log*
yarn-debug.log*
yarn-error.log*

# Flutter / Dart
**/build/
**/.dart_tool/
**/.flutter-plugins
**/.flutter-plugins-dependencies
**/.packages
**/.pub-cache/
**/.pub/
**/pubspec.lock
*.g.dart
*.freezed.dart

# IDE
.idea/
.vscode/
*.swp
*.swo
*~
.DS_Store

# Docker
docker-compose.override.yml

# Database
*.sql.bak

# sqlx offline metadata
# (this SHOULD be committed -- do not ignore .sqlx/)

# OS
Thumbs.db
.DS_Store

# Environment
.env
.env.*
!.env.example

# Coverage
coverage/
lcov.info
```
</action>
<acceptance_criteria>
- `test -f .gitignore && echo "exists"` outputs "exists"
- `grep "target/" .gitignore` finds Rust target exclusion
- `grep "node_modules/" .gitignore` finds Node.js exclusion
- `grep ".dart_tool/" .gitignore` finds Flutter exclusion
- `grep ".DS_Store" .gitignore` finds macOS exclusion
- `grep ".idea/" .gitignore` finds IDE exclusion
</acceptance_criteria>
</task>

<task id="01.3">
<title>Create .editorconfig for cross-language consistency</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.editorconfig (if exists)
</read_first>
<action>
Create `.editorconfig` at project root:

```ini
root = true

[*]
end_of_line = lf
insert_final_newline = true
trim_trailing_whitespace = true
charset = utf-8

[*.rs]
indent_style = space
indent_size = 4

[*.{ts,js,json}]
indent_style = space
indent_size = 2

[*.{dart}]
indent_style = space
indent_size = 2

[*.{yml,yaml}]
indent_style = space
indent_size = 2

[*.{md}]
trim_trailing_whitespace = false

[*.toml]
indent_style = space
indent_size = 2

[Dockerfile*]
indent_style = space
indent_size = 2

[*.sql]
indent_style = space
indent_size = 4
```
</action>
<acceptance_criteria>
- `test -f .editorconfig && echo "exists"` outputs "exists"
- `grep "root = true" .editorconfig` confirms root config
- `grep -A1 "\*.rs" .editorconfig | grep "indent_size = 4"` confirms Rust uses 4 spaces
- `grep -A1 "\*.{ts,js,json}" .editorconfig | grep "indent_size = 2"` confirms TS uses 2 spaces
- `grep -A1 "\*.{dart}" .editorconfig | grep "indent_size = 2"` confirms Dart uses 2 spaces
</acceptance_criteria>
</task>

<task id="01.4">
<title>Create .env.example template</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 8: Docker Compose for environment variables)
</read_first>
<action>
Create `.env.example` at project root with all environment variables needed for local development:

```bash
# PostgreSQL
DATABASE_URL=postgres://saju:saju_dev@localhost:5432/saju
POSTGRES_DB=saju
POSTGRES_USER=saju
POSTGRES_PASSWORD=saju_dev

# Redis
REDIS_URL=redis://localhost:6379/0
REDIS_BACKEND_URL=redis://localhost:6379/1

# Rust Backend
RUST_LOG=info
BACKEND_HOST=0.0.0.0
BACKEND_PORT=8080

# TypeScript Gateway
NODE_ENV=development
GATEWAY_PORT=3000
RUST_BACKEND_URL=http://localhost:8080

# JWT (generate a real secret for non-dev environments)
JWT_SECRET=dev-secret-change-in-production

# Claude API (Phase 5+)
# CLAUDE_API_KEY=

# Nano Banana (Phase 9+)
# NANO_BANANA_API_KEY=
```
</action>
<acceptance_criteria>
- `test -f .env.example && echo "exists"` outputs "exists"
- `grep "DATABASE_URL=" .env.example` finds PostgreSQL config
- `grep "REDIS_URL=" .env.example` finds Redis config
- `grep "RUST_BACKEND_URL=" .env.example` finds backend URL config
- `grep "GATEWAY_PORT=3000" .env.example` finds gateway port
- `grep "BACKEND_PORT=8080" .env.example` finds backend port
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `find . -name .gitkeep -type f | wc -l` returns at least 10 (confirming directories are trackable)
2. `test -f .gitignore && test -f .editorconfig && test -f .env.example && echo "all root files exist"` outputs "all root files exist"
3. The directory tree matches the structure defined in 01-RESEARCH.md Section 2

---
*Plan: 01-monorepo-structure*
*Phase: 01-project-infrastructure-database*
*Wave: 1*
