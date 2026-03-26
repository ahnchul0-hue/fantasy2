import type { MiddlewareHandler } from "hono";
import { verifyAccessToken } from "../services/jwt.js";
import { logger } from "./logger.js";

export type AuthVariables = {
  user: {
    sub: string;
    provider: string;
    tier: string;
    device_id: string;
  };
};

export const authMiddleware: MiddlewareHandler<{
  Variables: AuthVariables;
}> = async (c, next): Promise<Response | void> => {
  const authHeader = c.req.header("Authorization");

  if (!authHeader) {
    return c.json(
      { error: "Unauthorized", message: "Missing Authorization header" },
      401,
    );
  }

  if (!authHeader.startsWith("Bearer ")) {
    return c.json(
      { error: "Unauthorized", message: "Invalid Authorization header format" },
      401,
    );
  }

  const token = authHeader.slice(7); // Remove "Bearer " prefix

  if (!token) {
    return c.json(
      { error: "Unauthorized", message: "Missing bearer token" },
      401,
    );
  }

  try {
    const payload = await verifyAccessToken(token);

    c.set("user", {
      sub: payload.sub,
      provider: payload.provider,
      tier: payload.tier,
      device_id: payload.device_id,
    });

    await next();
  } catch (err) {
    const message = err instanceof Error ? err.message : "Token verification failed";

    logger.warn({ err: message }, "Auth middleware: token verification failed");

    return c.json(
      { error: "Unauthorized", message },
      401,
    );
  }
};
