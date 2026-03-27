import { Hono } from "hono";
import { cors } from "hono/cors";
import health from "./routes/health.js";
import auth from "./routes/auth.js";
import users from "./routes/users.js";
import saju from "./routes/saju.js";
import { loggerMiddleware } from "./middleware/logger.js";
import { errorHandler } from "./middleware/error-handler.js";

const app = new Hono();

// Global middleware
app.use("*", cors());
app.use("*", loggerMiddleware);

// Error handler
app.onError(errorHandler);

// Routes
app.route("/", health);
app.route("/auth", auth);
app.route("/users", users);
app.route("/api/saju", saju);

export default app;
