# Plan 08: Establish CI Pipeline

```yaml
wave: 5
depends_on: ["PLAN-02-rust-workspace", "PLAN-03-typescript-gateway", "PLAN-04-flutter-project"]
files_modified:
  - .github/workflows/ci.yml
autonomous: true
requirements: []
```

## Goal

Create a GitHub Actions CI pipeline (D-14) that runs lint, typecheck, and test for all three languages (Rust, TypeScript, Flutter) on every push and PR. The three jobs run in parallel for fast feedback.

## must_haves

- `.github/workflows/ci.yml` with three parallel jobs: rust, typescript, flutter
- Rust job: `cargo clippy`, `cargo test`, `cargo build --release` with PostgreSQL service container
- TypeScript job: `eslint`, `prettier --check`, `tsc --noEmit`, `vitest`
- Flutter job: `dart analyze --fatal-infos`, `flutter test`, `flutter build apk --debug`
- All jobs use caching (rust-cache, npm cache, flutter cache)
- Pipeline triggers on push to `main`/`develop` and all pull requests
- All three jobs pass green

## Tasks

<task id="08.1">
<title>Create GitHub Actions CI workflow</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 9: CI Pipeline)
- /Users/ahnchul0/Downloads/saju/.github/workflows/ (check for existing workflows)
</read_first>
<action>
Create `.github/workflows/ci.yml`:

```yaml
name: CI

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

env:
  CARGO_TERM_COLOR: always
  SQLX_OFFLINE: "true"

jobs:
  rust:
    name: Rust (lint + test + build)
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: services/backend

    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_DB: saju_test
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
        ports:
          - 5432:5432
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5

    env:
      DATABASE_URL: postgres://test:test@localhost:5432/saju_test

    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: services/backend -> target

      - name: Check formatting
        run: cargo fmt --check

      - name: Run clippy
        run: cargo clippy --all-targets -- -D warnings

      - name: Run tests
        run: cargo test --workspace

      - name: Build release
        run: cargo build --release

  typescript:
    name: TypeScript (lint + typecheck + test)
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: services/gateway

    steps:
      - uses: actions/checkout@v4

      - uses: actions/setup-node@v4
        with:
          node-version: "20"
          cache: "npm"
          cache-dependency-path: services/gateway/package-lock.json

      - name: Install dependencies
        run: npm ci

      - name: Lint
        run: npx eslint .

      - name: Format check
        run: npx prettier --check .

      - name: Type check
        run: npx tsc --noEmit

      - name: Run tests
        run: npm test

  flutter:
    name: Flutter (analyze + test + build)
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: apps/mobile

    steps:
      - uses: actions/checkout@v4

      - uses: subosito/flutter-action@v2
        with:
          flutter-version: "3.32.x"
          cache: true

      - name: Get dependencies
        run: flutter pub get

      - name: Analyze
        run: dart analyze --fatal-infos

      - name: Run tests
        run: flutter test

      - name: Build APK (debug)
        run: flutter build apk --debug
```
</action>
<acceptance_criteria>
- `test -f .github/workflows/ci.yml && echo "exists"` outputs "exists"
- `grep "name: CI" .github/workflows/ci.yml` confirms workflow name
- `grep "push:" .github/workflows/ci.yml` confirms push trigger
- `grep "pull_request:" .github/workflows/ci.yml` confirms PR trigger
- `grep "branches: \[main, develop\]" .github/workflows/ci.yml` confirms branch targets
- `grep "name: Rust" .github/workflows/ci.yml` confirms Rust job
- `grep "name: TypeScript" .github/workflows/ci.yml` confirms TypeScript job
- `grep "name: Flutter" .github/workflows/ci.yml` confirms Flutter job
- `grep "cargo clippy" .github/workflows/ci.yml` confirms Rust linting
- `grep "cargo test --workspace" .github/workflows/ci.yml` confirms Rust testing
- `grep "npx eslint" .github/workflows/ci.yml` confirms TS linting
- `grep "npm test" .github/workflows/ci.yml` confirms TS testing
- `grep "dart analyze --fatal-infos" .github/workflows/ci.yml` confirms Flutter analysis
- `grep "flutter test" .github/workflows/ci.yml` confirms Flutter testing
- `grep "flutter build apk --debug" .github/workflows/ci.yml` confirms Flutter build
- `grep "Swatinem/rust-cache" .github/workflows/ci.yml` confirms Rust cache
- `grep "subosito/flutter-action" .github/workflows/ci.yml` confirms Flutter action
- `grep "postgres:16" .github/workflows/ci.yml` confirms Postgres service
- `grep "SQLX_OFFLINE" .github/workflows/ci.yml` confirms sqlx offline mode
</acceptance_criteria>
</task>

<task id="08.2">
<title>Validate CI workflow YAML syntax</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.github/workflows/ci.yml (the file just created)
</read_first>
<action>
Validate the YAML syntax using a linter or by running:

```bash
# Install actionlint if available, or use python yaml parser
python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))" && echo "YAML valid"
```

Also verify the workflow structure manually:
1. Check that all `runs-on` values are valid (`ubuntu-latest`)
2. Check that all `uses` actions reference valid versions (`@v4`, `@v2`, `@stable`)
3. Check that `working-directory` paths match actual project structure
4. Check that environment variables are correctly set

If any issues are found, fix them in the CI workflow file.
</action>
<acceptance_criteria>
- `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))"` exits with code 0
- The file contains exactly 3 jobs: `rust`, `typescript`, `flutter`
- All working-directory paths reference existing directories (services/backend, services/gateway, apps/mobile)
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `.github/workflows/ci.yml` exists with valid YAML syntax
2. Three parallel jobs configured: rust, typescript, flutter
3. Each job includes lint, test, and build steps
4. Caching is configured for all three languages
5. PostgreSQL service container is configured for Rust tests
6. The workflow will trigger on push to main/develop and on all PRs

---
*Plan: 08-ci-pipeline*
*Phase: 01-project-infrastructure-database*
*Wave: 5*
