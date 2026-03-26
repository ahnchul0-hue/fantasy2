import { Hono } from "hono";
import { zValidator } from "@hono/zod-validator";
import { updateProfileSchema } from "../validators/users.js";
import * as backendClient from "../services/backend-client.js";
import { authMiddleware, type AuthVariables } from "../middleware/auth.js";
import { logger } from "../middleware/logger.js";

const users = new Hono<{ Variables: AuthVariables }>();

// Apply auth middleware to all user routes
users.use("*", authMiddleware);

/**
 * GET /users/me
 * Returns the current authenticated user's info.
 */
users.get("/me", async (c) => {
  const user = c.get("user");

  try {
    const userData = await backendClient.getUserById(user.sub);

    // Exclude sensitive fields from response
    return c.json({
      id: userData.id,
      provider: userData.provider,
      email: userData.email,
      nickname: userData.nickname,
      birth_date: userData.birth_date,
      birth_time: userData.birth_time,
      birth_type: userData.birth_type,
      is_leap_month: userData.is_leap_month,
      gender: userData.gender,
      subscription_tier: userData.subscription_tier,
      created_at: userData.created_at,
      updated_at: userData.updated_at,
    });
  } catch (err) {
    const message = err instanceof Error ? err.message : "Failed to get user";
    logger.error({ err: message, userId: user.sub }, "Failed to get user profile");

    if (err instanceof backendClient.BackendClientError && err.statusCode === 404) {
      return c.json(
        { error: "Not Found", message: "User not found" },
        404,
      );
    }

    return c.json(
      { error: "Internal Server Error", message: "Failed to get user profile" },
      500,
    );
  }
});

/**
 * PUT /users/me/profile
 * Updates the current user's birth profile.
 * PII protection: birth_date and birth_time values are NOT logged.
 */
users.put(
  "/me/profile",
  zValidator("json", updateProfileSchema),
  async (c) => {
    const user = c.get("user");
    const profile = c.req.valid("json");

    try {
      // Log only non-PII fields
      logger.info(
        {
          userId: user.sub,
          hasBirthDate: profile.birth_date !== undefined,
          hasBirthTime: profile.birth_time !== undefined,
          birthType: profile.birth_type,
        },
        "Updating user profile",
      );

      const updated = await backendClient.updateUserProfile(user.sub, profile);

      return c.json({
        id: updated.id,
        provider: updated.provider,
        email: updated.email,
        nickname: updated.nickname,
        birth_date: updated.birth_date,
        birth_time: updated.birth_time,
        birth_type: updated.birth_type,
        is_leap_month: updated.is_leap_month,
        gender: updated.gender,
        subscription_tier: updated.subscription_tier,
        created_at: updated.created_at,
        updated_at: updated.updated_at,
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : "Failed to update profile";
      logger.error({ err: message, userId: user.sub }, "Failed to update user profile");

      if (err instanceof backendClient.BackendClientError && err.statusCode === 404) {
        return c.json(
          { error: "Not Found", message: "User not found" },
          404,
        );
      }

      return c.json(
        { error: "Internal Server Error", message: "Failed to update profile" },
        500,
      );
    }
  },
);

export default users;
