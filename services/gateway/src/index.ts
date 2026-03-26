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
