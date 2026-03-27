import { describe, it, expect, vi, beforeEach } from "vitest";
import app from "../app.js";

// Mock the jwt module (used by auth middleware)
vi.mock("../services/jwt.js", () => ({
  verifyAccessToken: vi.fn(),
  decodeRefreshToken: vi.fn(),
  clearPublicKeyCache: vi.fn(),
}));

// Mock the backend-client module (saju routes proxy to backend)
vi.mock("../services/backend-client.js", () => ({
  findOrCreateUser: vi.fn(),
  generateTokens: vi.fn(),
  getManseryeok: vi.fn(),
  streamReading: vi.fn(),
  postReading: vi.fn(),
  BackendClientError: class BackendClientError extends Error {
    statusCode: number;
    endpoint: string;
    constructor(message: string, statusCode: number, endpoint: string) {
      super(message);
      this.name = "BackendClientError";
      this.statusCode = statusCode;
      this.endpoint = endpoint;
    }
  },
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

// Mock session module (needed for some middleware chains)
vi.mock("../services/session.js", () => ({
  createSession: vi.fn(),
  validateRefreshToken: vi.fn(),
  rotateRefreshToken: vi.fn(),
  removeSession: vi.fn(),
}));

// Mock social-auth module
vi.mock("../services/social-auth.js", () => ({
  verifySocialToken: vi.fn(),
}));

import { verifyAccessToken } from "../services/jwt.js";
import * as backendClient from "../services/backend-client.js";

const mockVerifyAccessToken = vi.mocked(verifyAccessToken);
const mockGetManseryeok = vi.mocked(backendClient.getManseryeok);
const mockStreamReading = vi.mocked(backendClient.streamReading);
const mockPostReading = vi.mocked(backendClient.postReading);

// Helper: set up auth mock to return a valid user
function setupValidAuth() {
  mockVerifyAccessToken.mockResolvedValue({
    sub: "user-uuid-1234",
    provider: "kakao",
    tier: "free",
    device_id: "device-1",
    iat: Math.floor(Date.now() / 1000),
    exp: Math.floor(Date.now() / 1000) + 900,
  });
}

// Helper: make an authenticated request
async function authenticatedRequest(
  method: string,
  url: string,
  body?: Record<string, unknown>,
): Promise<Response> {
  const init: RequestInit = {
    method,
    headers: {
      Authorization: "Bearer valid-test-token",
      "Content-Type": "application/json",
    },
  };
  if (body) {
    init.body = JSON.stringify(body);
  }
  return app.request(url, init);
}

describe("Saju Routes", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  // =========================================================================
  // Auth enforcement
  // =========================================================================

  describe("Authentication", () => {
    it("GET /api/saju/manseryeok returns 401 without auth token", async () => {
      const res = await app.request("/api/saju/manseryeok?birth_date=1990-03-15");
      expect(res.status).toBe(401);
    });

    it("POST /api/saju/reading returns 401 without auth token", async () => {
      const res = await app.request("/api/saju/reading", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ birth_date: "1990-03-15" }),
      });
      expect(res.status).toBe(401);
    });

    it("GET /api/saju/reading/stream returns 401 without auth token", async () => {
      const res = await app.request(
        "/api/saju/reading/stream?birth_date=1990-03-15&reading_type=basic",
      );
      expect(res.status).toBe(401);
    });
  });

  // =========================================================================
  // GET /api/saju/manseryeok
  // =========================================================================

  describe("GET /api/saju/manseryeok", () => {
    it("returns 400 without birth_date parameter", async () => {
      setupValidAuth();
      const res = await authenticatedRequest("GET", "/api/saju/manseryeok");
      expect(res.status).toBe(400);

      const body = await res.json();
      expect(body.message).toContain("birth_date");
    });

    it("returns manseryeok data on valid request", async () => {
      setupValidAuth();
      const mockResult = {
        pillars: {
          year: {
            stem_hanja: "庚",
            stem_korean: "경",
            stem_element: "금",
            branch_hanja: "午",
            branch_korean: "오",
            branch_element: "화",
            ten_god: "편인",
            hidden_stems: [{ hanja: "丁", korean: "정", element: "화" }],
          },
          month: {
            stem_hanja: "己",
            stem_korean: "기",
            stem_element: "토",
            branch_hanja: "卯",
            branch_korean: "묘",
            branch_element: "목",
            ten_god: "정관",
            hidden_stems: [{ hanja: "乙", korean: "을", element: "목" }],
          },
          day: {
            stem_hanja: "壬",
            stem_korean: "임",
            stem_element: "수",
            branch_hanja: "午",
            branch_korean: "오",
            branch_element: "화",
            ten_god: null,
            hidden_stems: [{ hanja: "丁", korean: "정", element: "화" }],
          },
          hour: null,
        },
        analysis: {
          day_master: "壬",
          day_master_element: "수",
          element_counts: { wood: 1, fire: 3, earth: 2, metal: 1, water: 1 },
          element_percentages: {},
          dominant_element: "화",
          weakest_element: "목",
          ten_gods: {},
        },
        lunar_date: { year: 1990, month: 2, day: 19, is_leap_month: false },
        solar_date: "1990-03-15",
        birth_time: null,
        timezone_note: "KST(UTC+9)",
      };

      mockGetManseryeok.mockResolvedValue(mockResult);

      const res = await authenticatedRequest(
        "GET",
        "/api/saju/manseryeok?birth_date=1990-03-15&calendar_type=solar",
      );
      expect(res.status).toBe(200);

      const body = await res.json();
      expect(body.pillars.year.stem_hanja).toBe("庚");
      expect(body.solar_date).toBe("1990-03-15");
    });
  });

  // =========================================================================
  // GET /api/saju/reading/stream
  // =========================================================================

  describe("GET /api/saju/reading/stream", () => {
    it("returns text/event-stream content type", async () => {
      setupValidAuth();

      // Create a mock ReadableStream that simulates SSE
      const encoder = new TextEncoder();
      const mockStream = new ReadableStream({
        start(controller) {
          controller.enqueue(
            encoder.encode('event: saju_data\ndata: {"pillars":{}}\n\n'),
          );
          controller.enqueue(
            encoder.encode('event: interpretation\ndata: Test interpretation\n\n'),
          );
          controller.enqueue(encoder.encode("event: done\ndata: \n\n"));
          controller.close();
        },
      });

      const mockResponse = new Response(mockStream, {
        status: 200,
        headers: { "Content-Type": "text/event-stream" },
      });
      mockStreamReading.mockResolvedValue(mockResponse);

      const res = await authenticatedRequest(
        "GET",
        "/api/saju/reading/stream?birth_date=1990-03-15&reading_type=basic&calendar_type=solar",
      );

      expect(res.status).toBe(200);
      expect(res.headers.get("Content-Type")).toBe("text/event-stream");
      expect(res.headers.get("Cache-Control")).toBe("no-cache");
    });

    it("returns 400 without birth_date", async () => {
      setupValidAuth();
      const res = await authenticatedRequest(
        "GET",
        "/api/saju/reading/stream?reading_type=basic",
      );
      expect(res.status).toBe(400);
    });
  });

  // =========================================================================
  // POST /api/saju/reading
  // =========================================================================

  describe("POST /api/saju/reading", () => {
    it("returns reading result on valid request", async () => {
      setupValidAuth();
      const mockResult = {
        saju_data: {
          pillars: { year: {}, month: {}, day: {}, hour: null },
          analysis: {},
          lunar_date: { year: 1990, month: 2, day: 19, is_leap_month: false },
          solar_date: "1990-03-15",
          birth_time: null,
          timezone_note: "KST(UTC+9)",
        },
        interpretation: "임수 일간의 기운이 강하게 흐르고...",
        reading_type: "basic",
        cached: false,
      };
      mockPostReading.mockResolvedValue(mockResult as never);

      const res = await authenticatedRequest("POST", "/api/saju/reading", {
        birth_date: "1990-03-15",
        reading_type: "basic",
        calendar_type: "solar",
      });

      expect(res.status).toBe(200);
      const body = await res.json();
      expect(body.interpretation).toContain("임수");
      expect(body.reading_type).toBe("basic");
    });

    it("returns 400 without birth_date in body", async () => {
      setupValidAuth();
      const res = await authenticatedRequest("POST", "/api/saju/reading", {
        reading_type: "basic",
      });
      expect(res.status).toBe(400);
    });
  });
});
