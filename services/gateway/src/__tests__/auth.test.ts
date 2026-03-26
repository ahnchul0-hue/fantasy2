import { describe, it, expect, vi, beforeEach } from "vitest";
import app from "../app.js";

// Mock the social-auth module
vi.mock("../services/social-auth.js", () => ({
  verifySocialToken: vi.fn(),
}));

// Mock the backend-client module
vi.mock("../services/backend-client.js", () => ({
  findOrCreateUser: vi.fn(),
  generateTokens: vi.fn(),
}));

// Mock the session module
vi.mock("../services/session.js", () => ({
  createSession: vi.fn(),
  validateRefreshToken: vi.fn(),
  rotateRefreshToken: vi.fn(),
  removeSession: vi.fn(),
}));

// Mock the jwt module
vi.mock("../services/jwt.js", () => ({
  verifyAccessToken: vi.fn(),
  decodeRefreshToken: vi.fn(),
  clearPublicKeyCache: vi.fn(),
}));

// Mock Redis
vi.mock("../lib/redis.js", () => ({
  getRedisClient: vi.fn(() => ({
    incr: vi.fn().mockResolvedValue(1),
    expire: vi.fn().mockResolvedValue(1),
    ping: vi.fn().mockResolvedValue("PONG"),
  })),
  checkRedisHealth: vi.fn().mockResolvedValue(true),
  closeRedis: vi.fn(),
}));

import { verifySocialToken } from "../services/social-auth.js";
import * as backendClient from "../services/backend-client.js";
import * as sessionService from "../services/session.js";
import { verifyAccessToken, decodeRefreshToken } from "../services/jwt.js";

const mockVerifySocialToken = vi.mocked(verifySocialToken);
const mockFindOrCreateUser = vi.mocked(backendClient.findOrCreateUser);
const mockGenerateTokens = vi.mocked(backendClient.generateTokens);
const mockCreateSession = vi.mocked(sessionService.createSession);
const mockValidateRefreshToken = vi.mocked(sessionService.validateRefreshToken);
const mockRotateRefreshToken = vi.mocked(sessionService.rotateRefreshToken);
const mockRemoveSession = vi.mocked(sessionService.removeSession);
const mockVerifyAccessToken = vi.mocked(verifyAccessToken);
const mockDecodeRefreshToken = vi.mocked(decodeRefreshToken);

describe("Auth Routes", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe("POST /auth/login", () => {
    const validLoginPayload = {
      provider: "kakao",
      social_token: "valid-kakao-token",
      device_id: "550e8400-e29b-41d4-a716-446655440000",
    };

    it("should return tokens on successful login", async () => {
      mockVerifySocialToken.mockResolvedValue({
        provider: "kakao",
        provider_id: "kakao-123",
        email: "user@example.com",
        nickname: "Test User",
      });

      mockFindOrCreateUser.mockResolvedValue({
        user: {
          id: "user-uuid-1234",
          provider: "kakao",
          provider_id: "kakao-123",
          email: "user@example.com",
          nickname: "Test User",
          birth_date: null,
          birth_time: null,
          birth_type: "solar",
          is_leap_month: false,
          gender: null,
          subscription_tier: "free",
          created_at: "2026-01-01T00:00:00Z",
          updated_at: "2026-01-01T00:00:00Z",
        },
        is_new: true,
      });

      mockGenerateTokens.mockResolvedValue({
        access_token: "access-token-value",
        refresh_token: "refresh-token-value",
        jti: "jti-uuid-value",
      });

      mockCreateSession.mockResolvedValue(undefined);

      const res = await app.request("/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validLoginPayload),
      });

      expect(res.status).toBe(200);
      const body = await res.json();
      expect(body.access_token).toBe("access-token-value");
      expect(body.refresh_token).toBe("refresh-token-value");
      expect(body.is_new).toBe(true);
      expect(body.user).toBeDefined();
      expect(body.user.id).toBe("user-uuid-1234");
      expect(body.user.provider).toBe("kakao");
      expect(body.user.subscription_tier).toBe("free");
    });

    it("should return 400 for unknown provider", async () => {
      const res = await app.request("/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          provider: "facebook",
          social_token: "some-token",
          device_id: "550e8400-e29b-41d4-a716-446655440000",
        }),
      });

      expect(res.status).toBe(400);
    });

    it("should return 401 for invalid social token", async () => {
      mockVerifySocialToken.mockRejectedValue(
        new Error("Kakao token verification failed: 401"),
      );

      const res = await app.request("/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validLoginPayload),
      });

      expect(res.status).toBe(401);
      const body = await res.json();
      expect(body.error).toBe("Unauthorized");
      expect(body.message).toContain("verification failed");
    });

    it("should return 500 on backend error", async () => {
      mockVerifySocialToken.mockResolvedValue({
        provider: "kakao",
        provider_id: "kakao-123",
      });

      mockFindOrCreateUser.mockRejectedValue(
        new Error("Backend connection refused"),
      );

      const res = await app.request("/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validLoginPayload),
      });

      expect(res.status).toBe(500);
      const body = await res.json();
      expect(body.error).toBe("Internal Server Error");
    });

    it("should call createSession with correct arguments", async () => {
      mockVerifySocialToken.mockResolvedValue({
        provider: "kakao",
        provider_id: "kakao-123",
      });

      mockFindOrCreateUser.mockResolvedValue({
        user: {
          id: "user-uuid-1234",
          provider: "kakao",
          provider_id: "kakao-123",
          subscription_tier: "free",
          created_at: "2026-01-01T00:00:00Z",
          updated_at: "2026-01-01T00:00:00Z",
        },
        is_new: false,
      });

      mockGenerateTokens.mockResolvedValue({
        access_token: "at",
        refresh_token: "rt",
        jti: "new-jti",
      });

      mockCreateSession.mockResolvedValue(undefined);

      await app.request("/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validLoginPayload),
      });

      expect(mockCreateSession).toHaveBeenCalledWith(
        "user-uuid-1234",
        "550e8400-e29b-41d4-a716-446655440000",
        "new-jti",
      );
    });
  });

  describe("POST /auth/refresh", () => {
    const validRefreshPayload = {
      refresh_token: "valid-refresh-token",
    };

    it("should return new token pair on successful refresh", async () => {
      mockDecodeRefreshToken.mockResolvedValue({
        sub: "user-uuid-1234",
        device_id: "device-1",
        jti: "old-jti",
        iat: Math.floor(Date.now() / 1000),
        exp: Math.floor(Date.now() / 1000) + 86400,
      });

      mockValidateRefreshToken.mockResolvedValue({
        valid: true,
        replay: false,
      });

      mockGenerateTokens.mockResolvedValue({
        access_token: "new-access-token",
        refresh_token: "new-refresh-token",
        jti: "new-jti",
      });

      mockRotateRefreshToken.mockResolvedValue(undefined);

      const res = await app.request("/auth/refresh", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validRefreshPayload),
      });

      expect(res.status).toBe(200);
      const body = await res.json();
      expect(body.access_token).toBe("new-access-token");
      expect(body.refresh_token).toBe("new-refresh-token");
    });

    it("should return 401 for expired refresh token", async () => {
      mockDecodeRefreshToken.mockRejectedValue(
        new Error("Refresh token has expired"),
      );

      const res = await app.request("/auth/refresh", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validRefreshPayload),
      });

      expect(res.status).toBe(401);
      const body = await res.json();
      expect(body.message).toContain("expired");
    });

    it("should return 401 on replay detection and invalidate all sessions", async () => {
      mockDecodeRefreshToken.mockResolvedValue({
        sub: "user-uuid-1234",
        device_id: "device-1",
        jti: "reused-jti",
        iat: Math.floor(Date.now() / 1000),
        exp: Math.floor(Date.now() / 1000) + 86400,
      });

      mockValidateRefreshToken.mockResolvedValue({
        valid: false,
        replay: true,
      });

      const res = await app.request("/auth/refresh", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validRefreshPayload),
      });

      expect(res.status).toBe(401);
      const body = await res.json();
      expect(body.message).toContain("token reuse detected");
    });

    it("should call rotateRefreshToken with old and new jti", async () => {
      mockDecodeRefreshToken.mockResolvedValue({
        sub: "user-uuid-1234",
        device_id: "device-1",
        jti: "old-jti",
        iat: Math.floor(Date.now() / 1000),
        exp: Math.floor(Date.now() / 1000) + 86400,
      });

      mockValidateRefreshToken.mockResolvedValue({
        valid: true,
        replay: false,
      });

      mockGenerateTokens.mockResolvedValue({
        access_token: "new-at",
        refresh_token: "new-rt",
        jti: "new-jti",
      });

      mockRotateRefreshToken.mockResolvedValue(undefined);

      await app.request("/auth/refresh", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(validRefreshPayload),
      });

      expect(mockRotateRefreshToken).toHaveBeenCalledWith(
        "user-uuid-1234",
        "device-1",
        "old-jti",
        "new-jti",
      );
    });
  });

  describe("POST /auth/logout", () => {
    it("should return 200 on successful logout", async () => {
      mockVerifyAccessToken.mockResolvedValue({
        sub: "user-uuid-1234",
        provider: "kakao",
        tier: "free",
        device_id: "device-1",
        iat: Math.floor(Date.now() / 1000),
        exp: Math.floor(Date.now() / 1000) + 900,
      });

      mockRemoveSession.mockResolvedValue(undefined);

      const res = await app.request("/auth/logout", {
        method: "POST",
        headers: {
          Authorization: "Bearer valid-access-token",
        },
      });

      expect(res.status).toBe(200);
      const body = await res.json();
      expect(body.message).toContain("Logged out");
    });

    it("should call removeSession with correct userId and deviceId", async () => {
      mockVerifyAccessToken.mockResolvedValue({
        sub: "user-uuid-1234",
        provider: "kakao",
        tier: "free",
        device_id: "device-1",
        iat: Math.floor(Date.now() / 1000),
        exp: Math.floor(Date.now() / 1000) + 900,
      });

      mockRemoveSession.mockResolvedValue(undefined);

      await app.request("/auth/logout", {
        method: "POST",
        headers: {
          Authorization: "Bearer valid-access-token",
        },
      });

      expect(mockRemoveSession).toHaveBeenCalledWith("user-uuid-1234", "device-1");
    });

    it("should return 401 without Authorization header", async () => {
      const res = await app.request("/auth/logout", {
        method: "POST",
      });

      expect(res.status).toBe(401);
      const body = await res.json();
      expect(body.error).toBe("Unauthorized");
    });

    it("should return 401 with invalid token", async () => {
      mockVerifyAccessToken.mockRejectedValue(
        new Error("Access token has expired"),
      );

      const res = await app.request("/auth/logout", {
        method: "POST",
        headers: {
          Authorization: "Bearer expired-token",
        },
      });

      expect(res.status).toBe(401);
    });
  });
});
