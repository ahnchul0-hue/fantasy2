import { serve } from "@hono/node-server";
import app from "./app.js";
import { logger } from "./middleware/logger.js";

// Start server
const port = parseInt(process.env.GATEWAY_PORT || "3000", 10);

serve({ fetch: app.fetch, port }, (info) => {
  logger.info(`Gateway server running on port ${info.port}`);
});

export default app;
