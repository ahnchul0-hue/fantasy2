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
