import * as jose from "jose";
import { logger } from "../middleware/logger.js";

export interface AccessTokenPayload {
  sub: string;       // user_id
  provider: string;
  tier: string;
  device_id: string;
  iat: number;
  exp: number;
}

export interface RefreshTokenPayload {
  sub: string;       // user_id
  device_id: string;
  jti: string;       // unique token identifier for rotation
  iat: number;
  exp: number;
}

// Cache the imported public key after first load
let cachedPublicKey: jose.CryptoKey | jose.KeyObject | null = null;

async function getPublicKey(): Promise<jose.CryptoKey | jose.KeyObject> {
  if (cachedPublicKey) {
    return cachedPublicKey;
  }

  const publicKeyPem = process.env.JWT_PUBLIC_KEY;
  if (!publicKeyPem) {
    throw new Error("JWT_PUBLIC_KEY environment variable is not set");
  }

  // Replace escaped newlines with actual newlines (env vars often escape them)
  const formattedPem = publicKeyPem.replace(/\\n/g, "\n");

  cachedPublicKey = await jose.importSPKI(formattedPem, "RS256");
  logger.info("JWT public key loaded and cached");

  return cachedPublicKey;
}

export async function verifyAccessToken(token: string): Promise<AccessTokenPayload> {
  const publicKey = await getPublicKey();

  try {
    const { payload } = await jose.jwtVerify(token, publicKey, {
      algorithms: ["RS256"],
    });

    // Validate required claims
    if (!payload.sub || typeof payload.sub !== "string") {
      throw new Error("Access token missing required 'sub' claim");
    }

    return {
      sub: payload.sub,
      provider: (payload.provider as string) || "",
      tier: (payload.tier as string) || "free",
      device_id: (payload.device_id as string) || "",
      iat: payload.iat ?? 0,
      exp: payload.exp ?? 0,
    };
  } catch (err) {
    if (err instanceof jose.errors.JWTExpired) {
      throw new Error("Access token has expired");
    }
    if (err instanceof jose.errors.JWTClaimValidationFailed) {
      throw new Error(`Access token claim validation failed: ${err.message}`);
    }
    if (err instanceof jose.errors.JWSSignatureVerificationFailed) {
      throw new Error("Access token has invalid signature");
    }
    if (err instanceof Error && err.message.includes("missing required")) {
      throw err;
    }
    const message = err instanceof Error ? err.message : "Unknown error";
    throw new Error(`Access token verification failed: ${message}`);
  }
}

export async function decodeRefreshToken(token: string): Promise<RefreshTokenPayload> {
  const publicKey = await getPublicKey();

  try {
    const { payload } = await jose.jwtVerify(token, publicKey, {
      algorithms: ["RS256"],
    });

    // Validate required claims
    if (!payload.sub || typeof payload.sub !== "string") {
      throw new Error("Refresh token missing required 'sub' claim");
    }
    if (!payload.jti || typeof payload.jti !== "string") {
      throw new Error("Refresh token missing required 'jti' claim");
    }

    return {
      sub: payload.sub,
      device_id: (payload.device_id as string) || "",
      jti: payload.jti,
      iat: payload.iat ?? 0,
      exp: payload.exp ?? 0,
    };
  } catch (err) {
    if (err instanceof jose.errors.JWTExpired) {
      throw new Error("Refresh token has expired");
    }
    if (err instanceof jose.errors.JWSSignatureVerificationFailed) {
      throw new Error("Refresh token has invalid signature");
    }
    if (err instanceof Error && err.message.includes("missing required")) {
      throw err;
    }
    const message = err instanceof Error ? err.message : "Unknown error";
    throw new Error(`Refresh token verification failed: ${message}`);
  }
}

/**
 * Clear the cached public key (useful for testing or key rotation)
 */
export function clearPublicKeyCache(): void {
  cachedPublicKey = null;
}
