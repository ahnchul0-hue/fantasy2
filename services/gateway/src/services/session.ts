import { getRedisClient } from "../lib/redis.js";
import { logger } from "../middleware/logger.js";

const MAX_SESSIONS_PER_USER = 3;
const REFRESH_TOKEN_TTL = 2592000; // 30 days in seconds
const USED_REFRESH_TTL = 604800;   // 7 days in seconds (for replay detection)

interface RefreshValidationResult {
  valid: boolean;
  replay: boolean;
}

/**
 * Create a new session for a user/device pair.
 * If the user exceeds MAX_SESSIONS_PER_USER, the oldest session is evicted.
 */
export async function createSession(
  userId: string,
  deviceId: string,
  refreshJti: string,
): Promise<void> {
  const redis = getRedisClient();
  const sessionKey = `session:${userId}`;
  const refreshKey = `refresh:${userId}:${deviceId}`;

  const now = Date.now();

  // Add device to session sorted set (score = timestamp)
  await redis.zadd(sessionKey, now, deviceId);

  // Check session count
  const count = await redis.zcard(sessionKey);

  if (count > MAX_SESSIONS_PER_USER) {
    // Remove oldest session(s)
    const removed = await redis.zpopmin(sessionKey, count - MAX_SESSIONS_PER_USER);

    // removed is [member1, score1, member2, score2, ...]
    for (let i = 0; i < removed.length; i += 2) {
      const removedDeviceId = removed[i];
      if (removedDeviceId) {
        const removedRefreshKey = `refresh:${userId}:${removedDeviceId}`;
        await redis.del(removedRefreshKey);
        logger.info(
          { userId, deviceId: removedDeviceId },
          "Evicted oldest session (max device limit reached)",
        );
      }
    }
  }

  // Store refresh token jti with TTL
  await redis.set(refreshKey, refreshJti, "EX", REFRESH_TOKEN_TTL);

  logger.info({ userId, deviceId }, "Session created");
}

/**
 * Validate a refresh token by checking the stored jti.
 * If mismatch detected (replay attack), all sessions are invalidated.
 */
export async function validateRefreshToken(
  userId: string,
  deviceId: string,
  jti: string,
): Promise<RefreshValidationResult> {
  const redis = getRedisClient();
  const refreshKey = `refresh:${userId}:${deviceId}`;

  const storedJti = await redis.get(refreshKey);

  // No stored jti means session doesn't exist
  if (!storedJti) {
    // Check if this jti was already used (replay of old token)
    const usedKey = `used_refresh:${jti}`;
    const wasUsed = await redis.exists(usedKey);

    if (wasUsed) {
      logger.warn({ userId, deviceId, jti }, "Replay attack detected: used refresh token");
      await invalidateAllSessions(userId);
      return { valid: false, replay: true };
    }

    return { valid: false, replay: false };
  }

  // Compare stored jti with provided jti
  if (storedJti !== jti) {
    logger.warn(
      { userId, deviceId, providedJti: jti, storedJti },
      "Replay attack detected: jti mismatch",
    );
    await invalidateAllSessions(userId);
    return { valid: false, replay: true };
  }

  return { valid: true, replay: false };
}

/**
 * Rotate a refresh token: store new jti and mark old jti as used.
 */
export async function rotateRefreshToken(
  userId: string,
  deviceId: string,
  oldJti: string,
  newJti: string,
): Promise<void> {
  const redis = getRedisClient();
  const refreshKey = `refresh:${userId}:${deviceId}`;

  // Store new jti
  await redis.set(refreshKey, newJti, "EX", REFRESH_TOKEN_TTL);

  // Mark old jti as used (for replay detection)
  const usedKey = `used_refresh:${oldJti}`;
  await redis.set(usedKey, "1", "EX", USED_REFRESH_TTL);

  logger.info({ userId, deviceId }, "Refresh token rotated");
}

/**
 * Remove a single session for a user/device pair.
 */
export async function removeSession(
  userId: string,
  deviceId: string,
): Promise<void> {
  const redis = getRedisClient();
  const sessionKey = `session:${userId}`;
  const refreshKey = `refresh:${userId}:${deviceId}`;

  await redis.zrem(sessionKey, deviceId);
  await redis.del(refreshKey);

  logger.info({ userId, deviceId }, "Session removed");
}

/**
 * Invalidate all sessions for a user (security measure on replay detection).
 */
export async function invalidateAllSessions(userId: string): Promise<void> {
  const redis = getRedisClient();
  const sessionKey = `session:${userId}`;

  // Get all device IDs
  const deviceIds = await redis.zrange(sessionKey, 0, -1);

  // Delete refresh tokens for all devices
  const deletePromises = deviceIds.map((dId) => {
    const refreshKey = `refresh:${userId}:${dId}`;
    return redis.del(refreshKey);
  });
  await Promise.all(deletePromises);

  // Delete session set
  await redis.del(sessionKey);

  logger.warn(
    { userId, deviceCount: deviceIds.length },
    "All sessions invalidated (security event)",
  );
}
