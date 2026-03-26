import { describe, it, expect } from "vitest";
import app from "../app.js";

describe("Health Check", () => {
  it("GET /health returns 200 with status ok", async () => {
    const res = await app.request("/health");
    expect(res.status).toBe(200);

    const body = await res.json();
    expect(body.status).toBe("ok");
    expect(body.version).toBe("0.1.0");
    expect(body.timestamp).toBeDefined();
    // Redis may be disconnected in test environment -- that's expected
    expect(body.services).toBeDefined();
    expect(body.services.redis).toMatch(/^(connected|disconnected)$/);
  });
});
