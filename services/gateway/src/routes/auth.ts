import { Hono } from "hono";
import { zValidator } from "@hono/zod-validator";
import { loginRequestSchema, refreshRequestSchema } from "../validators/auth.js";
import { verifySocialToken } from "../services/social-auth.js";
import * as backendClient from "../services/backend-client.js";
import * as sessionService from "../services/session.js";
import { decodeRefreshToken } from "../services/jwt.js";
import { authMiddleware, type AuthVariables } from "../middleware/auth.js";
import { getRedisClient } from "../lib/redis.js";
import { logger } from "../middleware/logger.js";

const auth = new Hono<{ Variables: AuthVariables }>();

// Rate limiting helper using Redis
async function checkRateLimit(
  ip: string,
  action: string,
  maxRequests: number,
  windowSeconds: number,
): Promise<boolean> {
  try {
    const redis = getRedisClient();
    const key = `ratelimit:${action}:${ip}`;
    const current = await redis.incr(key);

    if (current === 1) {
      await redis.expire(key, windowSeconds);
    }

    return current <= maxRequests;
  } catch {
    // If Redis is unavailable, allow the request (fail open)
    logger.warn({ ip, action }, "Rate limit check failed, allowing request");
    return true;
  }
}

/**
 * POST /auth/login
 * Validates social token, finds/creates user, issues JWT pair, stores session.
 */
auth.post(
  "/login",
  zValidator("json", loginRequestSchema),
  async (c) => {
    const ip = c.req.header("x-forwarded-for") || c.req.header("x-real-ip") || "unknown";
    const allowed = await checkRateLimit(ip, "login", 10, 60);
    if (!allowed) {
      return c.json(
        { error: "Too Many Requests", message: "Login rate limit exceeded. Try again later." },
        429,
      );
    }

    const { provider, social_token, device_id } = c.req.valid("json");

    try {
      // 1. Verify social token with provider API
      const verifiedUser = await verifySocialToken(provider, social_token);

      // 2. Find or create user in Rust backend
      const { user, is_new } = await backendClient.findOrCreateUser({
        provider: verifiedUser.provider,
        provider_id: verifiedUser.provider_id,
        email: verifiedUser.email,
        nickname: verifiedUser.nickname,
      });

      // 3. Generate JWT pair via Rust backend
      const tokens = await backendClient.generateTokens(
        user.id,
        provider,
        user.subscription_tier || "free",
        device_id,
      );

      // 4. Store session in Redis
      await sessionService.createSession(user.id, device_id, tokens.jti);

      logger.info(
        { userId: user.id, provider, isNew: is_new },
        "User login successful",
      );

      return c.json({
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        is_new,
        user: {
          id: user.id,
          provider: user.provider,
          email: user.email,
          nickname: user.nickname,
          subscription_tier: user.subscription_tier,
          birth_date: user.birth_date,
          birth_time: user.birth_time,
          birth_type: user.birth_type,
          gender: user.gender,
        },
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : "Login failed";
      logger.error({ err: message, provider }, "Login failed");

      if (message.includes("verification failed")) {
        return c.json(
          { error: "Unauthorized", message: "Social token verification failed" },
          401,
        );
      }

      return c.json(
        { error: "Internal Server Error", message: "Login failed" },
        500,
      );
    }
  },
);

/**
 * POST /auth/refresh
 * Validates refresh token with rotation and replay detection.
 */
auth.post(
  "/refresh",
  zValidator("json", refreshRequestSchema),
  async (c) => {
    const ip = c.req.header("x-forwarded-for") || c.req.header("x-real-ip") || "unknown";
    const allowed = await checkRateLimit(ip, "refresh", 20, 60);
    if (!allowed) {
      return c.json(
        { error: "Too Many Requests", message: "Refresh rate limit exceeded. Try again later." },
        429,
      );
    }

    const { refresh_token } = c.req.valid("json");

    try {
      // 1. Decode refresh token to get sub, device_id, jti
      const decoded = await decodeRefreshToken(refresh_token);

      // 2. Validate refresh token in Redis
      const validation = await sessionService.validateRefreshToken(
        decoded.sub,
        decoded.device_id,
        decoded.jti,
      );

      if (!validation.valid) {
        if (validation.replay) {
          logger.warn(
            { userId: decoded.sub, deviceId: decoded.device_id },
            "Refresh token replay detected, all sessions invalidated",
          );
          return c.json(
            {
              error: "Unauthorized",
              message: "Security violation: token reuse detected. All sessions have been invalidated. Please log in again.",
            },
            401,
          );
        }
        return c.json(
          { error: "Unauthorized", message: "Invalid refresh token" },
          401,
        );
      }

      // 3. Generate new token pair
      const tokens = await backendClient.generateTokens(
        decoded.sub,
        "", // provider not needed for refresh
        "", // tier will be fetched by backend from DB
        decoded.device_id,
      );

      // 4. Rotate refresh token in Redis
      await sessionService.rotateRefreshToken(
        decoded.sub,
        decoded.device_id,
        decoded.jti,
        tokens.jti,
      );

      logger.info({ userId: decoded.sub }, "Token refresh successful");

      return c.json({
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : "Refresh failed";
      logger.error({ err: message }, "Token refresh failed");

      if (message.includes("expired")) {
        return c.json(
          { error: "Unauthorized", message: "Refresh token has expired" },
          401,
        );
      }

      return c.json(
        { error: "Unauthorized", message: "Invalid refresh token" },
        401,
      );
    }
  },
);

/**
 * POST /auth/logout
 * Removes the current device session from Redis.
 */
auth.post("/logout", authMiddleware, async (c) => {
  const user = c.get("user");

  try {
    await sessionService.removeSession(user.sub, user.device_id);

    logger.info({ userId: user.sub, deviceId: user.device_id }, "User logged out");

    return c.json({ message: "Logged out successfully" });
  } catch (err) {
    const message = err instanceof Error ? err.message : "Logout failed";
    logger.error({ err: message, userId: user.sub }, "Logout failed");

    return c.json(
      { error: "Internal Server Error", message: "Logout failed" },
      500,
    );
  }
});

export default auth;
