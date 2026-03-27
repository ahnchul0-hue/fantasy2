import { Hono } from "hono";
import { authMiddleware, type AuthVariables } from "../middleware/auth.js";
import { getManseryeok, streamReading, postReading, BackendClientError } from "../services/backend-client.js";
import { logger } from "../middleware/logger.js";

const saju = new Hono<{ Variables: AuthVariables }>();

// Apply auth middleware to all saju routes
saju.use("/*", authMiddleware);

/**
 * GET /api/saju/manseryeok
 * Proxy to Rust backend for 만세력 (pillar calculation).
 * Returns computed saju pillars and analysis without AI interpretation.
 */
saju.get("/manseryeok", async (c) => {
  const user = c.get("user");
  const params = {
    birth_date: c.req.query("birth_date") || "",
    birth_time: c.req.query("birth_time"),
    calendar_type: c.req.query("calendar_type") || "solar",
    is_leap_month: c.req.query("is_leap_month") === "true" ? true : undefined,
    gender: c.req.query("gender"),
  };

  if (!params.birth_date) {
    return c.json({ error: "Bad Request", message: "birth_date is required" }, 400);
  }

  try {
    const result = await getManseryeok(user.sub, params);
    return c.json(result);
  } catch (err) {
    const message = err instanceof Error ? err.message : "Failed to get manseryeok";
    logger.error({ err: message, userId: user.sub }, "Manseryeok request failed");

    if (err instanceof BackendClientError) {
      return c.json(
        { error: "Backend Error", message: `Manseryeok calculation failed: ${err.statusCode}` },
        err.statusCode as 400 | 404 | 500,
      );
    }

    return c.json(
      { error: "Internal Server Error", message: "Failed to calculate manseryeok" },
      500,
    );
  }
});

/**
 * GET /api/saju/reading/stream
 * Transparent SSE proxy to Rust backend for streaming saju reading.
 * Forwards the backend SSE event stream directly to the client.
 */
saju.get("/reading/stream", async (c) => {
  const user = c.get("user");
  const params = {
    birth_date: c.req.query("birth_date") || "",
    birth_time: c.req.query("birth_time"),
    calendar_type: c.req.query("calendar_type") || "solar",
    is_leap_month: c.req.query("is_leap_month") === "true" ? true : undefined,
    gender: c.req.query("gender"),
    reading_type: c.req.query("reading_type") || "basic",
  };

  if (!params.birth_date) {
    return c.json({ error: "Bad Request", message: "birth_date is required" }, 400);
  }

  try {
    const backendResponse = await streamReading(user.sub, params);

    // Transparent SSE proxy: forward backend stream to client
    return new Response(backendResponse.body, {
      status: 200,
      headers: {
        "Content-Type": "text/event-stream",
        "Cache-Control": "no-cache",
        "Connection": "keep-alive",
        "X-Accel-Buffering": "no", // Disable nginx buffering
      },
    });
  } catch (err) {
    const message = err instanceof Error ? err.message : "Failed to stream reading";
    logger.error({ err: message, userId: user.sub }, "Streaming reading request failed");

    if (err instanceof BackendClientError) {
      return c.json(
        { error: "Backend Error", message: `Reading stream failed: ${err.statusCode}` },
        err.statusCode as 400 | 404 | 500,
      );
    }

    return c.json(
      { error: "Internal Server Error", message: "Failed to stream saju reading" },
      500,
    );
  }
});

/**
 * POST /api/saju/reading
 * Non-streaming fallback for saju reading.
 * Returns the full reading result as JSON.
 */
saju.post("/reading", async (c) => {
  const user = c.get("user");

  let body: Record<string, unknown>;
  try {
    body = await c.req.json();
  } catch {
    return c.json({ error: "Bad Request", message: "Invalid JSON body" }, 400);
  }

  if (!body.birth_date) {
    return c.json({ error: "Bad Request", message: "birth_date is required" }, 400);
  }

  try {
    const result = await postReading(user.sub, {
      birth_date: String(body.birth_date),
      birth_time: body.birth_time ? String(body.birth_time) : undefined,
      calendar_type: body.calendar_type ? String(body.calendar_type) : "solar",
      is_leap_month: body.is_leap_month === true ? true : undefined,
      gender: body.gender ? String(body.gender) : undefined,
      reading_type: body.reading_type ? String(body.reading_type) : "basic",
    });
    return c.json(result);
  } catch (err) {
    const message = err instanceof Error ? err.message : "Failed to get reading";
    logger.error({ err: message, userId: user.sub }, "Reading request failed");

    if (err instanceof BackendClientError) {
      return c.json(
        { error: "Backend Error", message: `Reading failed: ${err.statusCode}` },
        err.statusCode as 400 | 404 | 500,
      );
    }

    return c.json(
      { error: "Internal Server Error", message: "Failed to get saju reading" },
      500,
    );
  }
});

export default saju;
