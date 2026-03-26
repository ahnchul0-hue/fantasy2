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
