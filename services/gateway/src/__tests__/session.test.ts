import { describe, it, expect, vi, beforeEach } from "vitest";

// Mock Redis before importing session module
const mockRedis = {
  zadd: vi.fn().mockResolvedValue(1),
  zcard: vi.fn().mockResolvedValue(1),
  zpopmin: vi.fn().mockResolvedValue([]),
  zrange: vi.fn().mockResolvedValue([]),
  zrem: vi.fn().mockResolvedValue(1),
  set: vi.fn().mockResolvedValue("OK"),
  get: vi.fn().mockResolvedValue(null),
  del: vi.fn().mockResolvedValue(1),
  exists: vi.fn().mockResolvedValue(0),
};

vi.mock("../lib/redis.js", () => ({
  getRedisClient: vi.fn(() => mockRedis),
  checkRedisHealth: vi.fn().mockResolvedValue(true),
  closeRedis: vi.fn(),
}));

// Suppress logger output in tests
vi.mock("../middleware/logger.js", () => ({
  logger: {
    info: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
    debug: vi.fn(),
  },
}));

import {
  createSession,
  validateRefreshToken,
  rotateRefreshToken,
  removeSession,
  invalidateAllSessions,
} from "../services/session.js";

describe("Session Service", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // Reset default return values
    mockRedis.zadd.mockResolvedValue(1);
    mockRedis.zcard.mockResolvedValue(1);
    mockRedis.zpopmin.mockResolvedValue([]);
    mockRedis.zrange.mockResolvedValue([]);
    mockRedis.zrem.mockResolvedValue(1);
    mockRedis.set.mockResolvedValue("OK");
    mockRedis.get.mockResolvedValue(null);
    mockRedis.del.mockResolvedValue(1);
    mockRedis.exists.mockResolvedValue(0);
  });

  describe("createSession", () => {
    it("should store device in sorted set with timestamp score", async () => {
      await createSession("user-1", "device-1", "jti-1");

      expect(mockRedis.zadd).toHaveBeenCalledWith(
        "session:user-1",
        expect.any(Number),
        "device-1",
      );
    });

    it("should store refresh token jti with TTL", async () => {
      await createSession("user-1", "device-1", "jti-1");

      expect(mockRedis.set).toHaveBeenCalledWith(
        "refresh:user-1:device-1",
        "jti-1",
        "EX",
        2592000, // 30 days
      );
    });

    it("should evict oldest session when 4th device logs in (MAX_SESSIONS=3)", async () => {
      // After adding, there are 4 sessions (exceeds limit of 3)
      mockRedis.zcard.mockResolvedValue(4);
      // zpopmin returns [deviceId, score, ...]
      mockRedis.zpopmin.mockResolvedValue(["old-device", "1000000"]);

      await createSession("user-1", "device-4", "jti-4");

      // Should call zpopmin to remove 1 oldest session (4 - 3 = 1)
      expect(mockRedis.zpopmin).toHaveBeenCalledWith("session:user-1", 1);
      // Should delete the refresh key for the evicted device
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:old-device");
    });

    it("should not evict sessions when at or below limit", async () => {
      mockRedis.zcard.mockResolvedValue(3);

      await createSession("user-1", "device-3", "jti-3");

      expect(mockRedis.zpopmin).not.toHaveBeenCalled();
    });
  });

  describe("validateRefreshToken", () => {
    it("should succeed with matching jti", async () => {
      mockRedis.get.mockResolvedValue("correct-jti");

      const result = await validateRefreshToken("user-1", "device-1", "correct-jti");

      expect(result.valid).toBe(true);
      expect(result.replay).toBe(false);
    });

    it("should fail on jti mismatch (replay detection)", async () => {
      mockRedis.get.mockResolvedValue("stored-jti-v2");

      const result = await validateRefreshToken("user-1", "device-1", "old-jti-v1");

      expect(result.valid).toBe(false);
      expect(result.replay).toBe(true);
    });

    it("should trigger invalidateAllSessions on jti mismatch", async () => {
      mockRedis.get.mockResolvedValue("stored-jti");
      mockRedis.zrange.mockResolvedValue(["device-1", "device-2"]);

      await validateRefreshToken("user-1", "device-1", "wrong-jti");

      // Should have fetched all device IDs for the user
      expect(mockRedis.zrange).toHaveBeenCalledWith("session:user-1", 0, -1);
      // Should have deleted refresh keys for all devices
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-1");
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-2");
      // Should have deleted the session set
      expect(mockRedis.del).toHaveBeenCalledWith("session:user-1");
    });

    it("should detect replay when session is gone but jti was previously used", async () => {
      // No stored jti (session removed)
      mockRedis.get.mockResolvedValue(null);
      // But the jti was previously used
      mockRedis.exists.mockResolvedValue(1);

      const result = await validateRefreshToken("user-1", "device-1", "used-jti");

      expect(result.valid).toBe(false);
      expect(result.replay).toBe(true);
    });

    it("should return invalid (not replay) when session simply does not exist", async () => {
      mockRedis.get.mockResolvedValue(null);
      mockRedis.exists.mockResolvedValue(0);

      const result = await validateRefreshToken("user-1", "device-99", "some-jti");

      expect(result.valid).toBe(false);
      expect(result.replay).toBe(false);
    });
  });

  describe("rotateRefreshToken", () => {
    it("should store new jti and mark old jti as used", async () => {
      await rotateRefreshToken("user-1", "device-1", "old-jti", "new-jti");

      // Should store new jti
      expect(mockRedis.set).toHaveBeenCalledWith(
        "refresh:user-1:device-1",
        "new-jti",
        "EX",
        2592000, // 30 days
      );

      // Should mark old jti as used with TTL
      expect(mockRedis.set).toHaveBeenCalledWith(
        "used_refresh:old-jti",
        "1",
        "EX",
        604800, // 7 days
      );
    });
  });

  describe("removeSession", () => {
    it("should clear device from sorted set and delete refresh key", async () => {
      await removeSession("user-1", "device-1");

      expect(mockRedis.zrem).toHaveBeenCalledWith("session:user-1", "device-1");
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-1");
    });
  });

  describe("invalidateAllSessions", () => {
    it("should delete all refresh keys and session set", async () => {
      mockRedis.zrange.mockResolvedValue(["device-1", "device-2", "device-3"]);

      await invalidateAllSessions("user-1");

      // Should delete refresh key for each device
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-1");
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-2");
      expect(mockRedis.del).toHaveBeenCalledWith("refresh:user-1:device-3");

      // Should delete the session sorted set
      expect(mockRedis.del).toHaveBeenCalledWith("session:user-1");
    });

    it("should handle user with no sessions gracefully", async () => {
      mockRedis.zrange.mockResolvedValue([]);

      await invalidateAllSessions("user-no-sessions");

      // Should still delete the session key even if empty
      expect(mockRedis.del).toHaveBeenCalledWith("session:user-no-sessions");
    });
  });
});
