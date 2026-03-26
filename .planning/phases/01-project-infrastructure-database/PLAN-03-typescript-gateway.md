# Plan 03: Set Up TypeScript Gateway Project

```yaml
wave: 2
depends_on: ["PLAN-01-monorepo-structure"]
files_modified:
  - services/gateway/package.json
  - services/gateway/tsconfig.json
  - services/gateway/eslint.config.js
  - services/gateway/.prettierrc
  - services/gateway/src/index.ts
  - services/gateway/src/routes/health.ts
  - services/gateway/src/middleware/logger.ts
  - services/gateway/src/middleware/error-handler.ts
  - services/gateway/vitest.config.ts
  - services/gateway/src/__tests__/health.test.ts
autonomous: true
requirements: []
```

## Goal

Create the TypeScript API Gateway project with Hono 4.x, Zod, strict TypeScript config, ESLint + Prettier, health check route, error handling middleware, request logging, and Vitest test configuration. `npm run build` must produce `dist/` and `npm test` must pass.

## must_haves

- Hono 4.x with `@hono/node-server` for Node.js runtime
- Zod 3.24.x with `@hono/zod-validator` for request validation
- Strict `tsconfig.json` configuration
- ESLint flat config + Prettier for code quality (D-07)
- Health check route at `GET /health` returning `{"status":"ok"}`
- Request logging middleware with pino
- Error handling middleware
- Vitest configured and passing with at least one test
- `npm run build` produces `dist/` directory
- `npm run dev` starts the server with hot reload via `tsx watch`

## Tasks

<task id="03.1">
<title>Create package.json with all dependencies</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 4: TypeScript Gateway)
- /Users/ahnchul0/Downloads/saju/.planning/research/STACK.md (TypeScript API Gateway Stack)
</read_first>
<action>
Create `services/gateway/package.json`:

```json
{
  "name": "saju-gateway",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "scripts": {
    "dev": "tsx watch src/index.ts",
    "build": "tsc",
    "start": "node dist/index.js",
    "test": "vitest run",
    "test:watch": "vitest",
    "lint": "eslint .",
    "lint:fix": "eslint . --fix",
    "format": "prettier --write .",
    "format:check": "prettier --check .",
    "typecheck": "tsc --noEmit"
  },
  "dependencies": {
    "hono": "^4.0.0",
    "@hono/node-server": "^1.0.0",
    "zod": "^3.24.0",
    "@hono/zod-validator": "^0.7.0",
    "jose": "^6.0.0",
    "ioredis": "^5.0.0",
    "pino": "^9.0.0",
    "pino-pretty": "^11.0.0"
  },
  "devDependencies": {
    "typescript": "^5.7.0",
    "@types/node": "^20.0.0",
    "tsx": "^4.0.0",
    "vitest": "^2.0.0",
    "eslint": "^9.0.0",
    "@eslint/js": "^9.0.0",
    "typescript-eslint": "^8.0.0",
    "prettier": "^3.0.0",
    "eslint-config-prettier": "^9.0.0"
  },
  "engines": {
    "node": ">=20.0.0"
  }
}
```

Then run `cd services/gateway && npm install` to generate `package-lock.json`.
</action>
<acceptance_criteria>
- `test -f services/gateway/package.json && echo "exists"` outputs "exists"
- `grep '"hono"' services/gateway/package.json` finds hono dependency
- `grep '"zod"' services/gateway/package.json` finds zod dependency
- `grep '"@hono/node-server"' services/gateway/package.json` finds node-server
- `grep '"pino"' services/gateway/package.json` finds pino logger
- `grep '"vitest"' services/gateway/package.json` finds vitest
- `grep '"typescript"' services/gateway/package.json` finds typescript
- `test -f services/gateway/package-lock.json && echo "exists"` outputs "exists" (after npm install)
- `test -d services/gateway/node_modules && echo "exists"` outputs "exists"
</acceptance_criteria>
</task>

<task id="03.2">
<title>Create tsconfig.json with strict mode</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify module type)
</read_first>
<action>
Create `services/gateway/tsconfig.json`:

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "lib": ["ES2022"],
    "outDir": "./dist",
    "rootDir": "./src",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "resolveJsonModule": true,
    "declaration": true,
    "declarationMap": true,
    "sourceMap": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "noImplicitReturns": true
  },
  "include": ["src/**/*.ts"],
  "exclude": ["node_modules", "dist", "**/*.test.ts"]
}
```
</action>
<acceptance_criteria>
- `test -f services/gateway/tsconfig.json && echo "exists"` outputs "exists"
- `grep '"strict": true' services/gateway/tsconfig.json` confirms strict mode
- `grep '"outDir": "./dist"' services/gateway/tsconfig.json` confirms output directory
- `grep '"module": "NodeNext"' services/gateway/tsconfig.json` confirms module system
</acceptance_criteria>
</task>

<task id="03.3">
<title>Create ESLint flat config and Prettier config</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify eslint version)
</read_first>
<action>
Create `services/gateway/eslint.config.js`:

```js
import js from "@eslint/js";
import tseslint from "typescript-eslint";
import prettierConfig from "eslint-config-prettier";

export default tseslint.config(
  js.configs.recommended,
  ...tseslint.configs.recommended,
  prettierConfig,
  {
    rules: {
      "@typescript-eslint/no-unused-vars": [
        "error",
        { argsIgnorePattern: "^_" },
      ],
      "@typescript-eslint/explicit-function-return-type": "off",
      "@typescript-eslint/no-explicit-any": "warn",
    },
  },
  {
    ignores: ["dist/", "node_modules/", "*.config.js"],
  }
);
```

Create `services/gateway/.prettierrc`:

```json
{
  "semi": true,
  "trailingComma": "all",
  "singleQuote": false,
  "printWidth": 100,
  "tabWidth": 2
}
```
</action>
<acceptance_criteria>
- `test -f services/gateway/eslint.config.js && echo "exists"` outputs "exists"
- `grep "typescript-eslint" services/gateway/eslint.config.js` confirms TS ESLint config
- `grep "prettierConfig" services/gateway/eslint.config.js` confirms prettier integration
- `test -f services/gateway/.prettierrc && echo "exists"` outputs "exists"
- `grep '"semi": true' services/gateway/.prettierrc` confirms prettier config
</acceptance_criteria>
</task>

<task id="03.4">
<title>Create health check route, middleware, and main entry point</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/tsconfig.json (verify src directory)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 4: Phase 1 Contents)
</read_first>
<action>
Create `services/gateway/src/routes/health.ts`:

```typescript
import { Hono } from "hono";

const health = new Hono();

health.get("/health", (c) => {
  return c.json({
    status: "ok",
    version: "0.1.0",
    timestamp: new Date().toISOString(),
  });
});

export default health;
```

Create `services/gateway/src/middleware/logger.ts`:

```typescript
import { MiddlewareHandler } from "hono";
import pino from "pino";

export const logger = pino({
  level: process.env.LOG_LEVEL || "info",
  transport:
    process.env.NODE_ENV !== "production"
      ? { target: "pino-pretty", options: { colorize: true } }
      : undefined,
});

export const loggerMiddleware: MiddlewareHandler = async (c, next) => {
  const start = Date.now();
  const method = c.req.method;
  const path = c.req.path;

  await next();

  const duration = Date.now() - start;
  const status = c.res.status;

  logger.info({ method, path, status, duration }, "request completed");
};
```

Create `services/gateway/src/middleware/error-handler.ts`:

```typescript
import { ErrorHandler } from "hono";
import { logger } from "./logger.js";

export const errorHandler: ErrorHandler = (err, c) => {
  logger.error({ err: err.message, stack: err.stack }, "unhandled error");

  return c.json(
    {
      error: "Internal Server Error",
      message: process.env.NODE_ENV !== "production" ? err.message : undefined,
    },
    500,
  );
};
```

Create `services/gateway/src/index.ts`:

```typescript
import { serve } from "@hono/node-server";
import { Hono } from "hono";
import { cors } from "hono/cors";
import health from "./routes/health.js";
import { loggerMiddleware, logger } from "./middleware/logger.js";
import { errorHandler } from "./middleware/error-handler.js";

const app = new Hono();

// Global middleware
app.use("*", cors());
app.use("*", loggerMiddleware);

// Error handler
app.onError(errorHandler);

// Routes
app.route("/", health);

// Start server
const port = parseInt(process.env.GATEWAY_PORT || "3000", 10);

serve({ fetch: app.fetch, port }, (info) => {
  logger.info(`Gateway server running on port ${info.port}`);
});

export default app;
```
</action>
<acceptance_criteria>
- `test -f services/gateway/src/index.ts && echo "exists"` outputs "exists"
- `test -f services/gateway/src/routes/health.ts && echo "exists"` outputs "exists"
- `test -f services/gateway/src/middleware/logger.ts && echo "exists"` outputs "exists"
- `test -f services/gateway/src/middleware/error-handler.ts && echo "exists"` outputs "exists"
- `grep '"/health"' services/gateway/src/routes/health.ts` confirms health route
- `grep '"status": "ok"' services/gateway/src/routes/health.ts` confirms response body (or equivalent)
- `grep "loggerMiddleware" services/gateway/src/index.ts` confirms middleware usage
- `grep "errorHandler" services/gateway/src/index.ts` confirms error handler usage
- `grep "cors" services/gateway/src/index.ts` confirms CORS middleware
</acceptance_criteria>
</task>

<task id="03.5">
<title>Create Vitest config and health check test</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/src/routes/health.ts (verify health route exports)
</read_first>
<action>
Create `services/gateway/vitest.config.ts`:

```typescript
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    globals: true,
    environment: "node",
    include: ["src/**/*.test.ts"],
  },
});
```

Create `services/gateway/src/__tests__/health.test.ts`:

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
  });
});
```

Note: The test uses Hono's built-in `app.request()` for testing without starting a server.
</action>
<acceptance_criteria>
- `test -f services/gateway/vitest.config.ts && echo "exists"` outputs "exists"
- `test -f services/gateway/src/__tests__/health.test.ts && echo "exists"` outputs "exists"
- `grep "health" services/gateway/src/__tests__/health.test.ts` confirms health test exists
- `grep "expect(res.status).toBe(200)" services/gateway/src/__tests__/health.test.ts` confirms status assertion
</acceptance_criteria>
</task>

<task id="03.6">
<title>Verify gateway builds, lints, and tests pass</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/gateway/package.json (verify scripts)
</read_first>
<action>
Run the following commands from `services/gateway/`:

```bash
cd services/gateway
npm run build          # produces dist/ directory
npm run typecheck      # tsc --noEmit passes
npm run lint           # eslint passes
npm run format:check   # prettier passes
npm test               # vitest passes health check test
```

All commands must exit with code 0. Fix any TypeScript errors, lint issues, or test failures before completing.
</action>
<acceptance_criteria>
- `cd services/gateway && npm run build` exits with code 0
- `test -d services/gateway/dist && echo "exists"` outputs "exists" (dist directory created)
- `cd services/gateway && npm run typecheck` exits with code 0
- `cd services/gateway && npm test` exits with code 0 and reports 1 test passing
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `cd services/gateway && npm run build` produces `dist/` with compiled JavaScript
2. `cd services/gateway && npm test` passes with health check test
3. `cd services/gateway && npm run lint` passes clean
4. `cd services/gateway && npm run format:check` passes clean

---
*Plan: 03-typescript-gateway*
*Phase: 01-project-infrastructure-database*
*Wave: 2*
