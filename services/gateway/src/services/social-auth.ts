import * as jose from "jose";
import { logger } from "../middleware/logger.js";
import type { SocialProvider } from "../validators/auth.js";

export interface VerifiedSocialUser {
  provider: SocialProvider;
  provider_id: string;
  email?: string;
  nickname?: string;
}

// Cache JWKS key sets to avoid re-fetching on every request
let appleJWKS: ReturnType<typeof jose.createRemoteJWKSet> | null = null;
let googleJWKS: ReturnType<typeof jose.createRemoteJWKSet> | null = null;

function getAppleJWKS(): ReturnType<typeof jose.createRemoteJWKSet> {
  if (!appleJWKS) {
    appleJWKS = jose.createRemoteJWKSet(
      new URL("https://appleid.apple.com/auth/keys"),
    );
  }
  return appleJWKS;
}

function getGoogleJWKS(): ReturnType<typeof jose.createRemoteJWKSet> {
  if (!googleJWKS) {
    googleJWKS = jose.createRemoteJWKSet(
      new URL("https://www.googleapis.com/oauth2/v3/certs"),
    );
  }
  return googleJWKS;
}

async function verifyKakaoToken(token: string): Promise<VerifiedSocialUser> {
  const response = await fetch("https://kapi.kakao.com/v2/user/me", {
    headers: {
      Authorization: `Bearer ${token}`,
      "Content-Type": "application/x-www-form-urlencoded;charset=utf-8",
    },
  });

  if (!response.ok) {
    const errorBody = await response.text();
    logger.error({ status: response.status, body: errorBody }, "Kakao token verification failed");
    throw new Error(`Kakao token verification failed: ${response.status}`);
  }

  const data = (await response.json()) as {
    id: number;
    kakao_account?: { email?: string };
    properties?: { nickname?: string };
  };

  return {
    provider: "kakao",
    provider_id: String(data.id),
    email: data.kakao_account?.email,
    nickname: data.properties?.nickname,
  };
}

async function verifyNaverToken(token: string): Promise<VerifiedSocialUser> {
  const response = await fetch("https://openapi.naver.com/v1/nid/me", {
    headers: {
      Authorization: `Bearer ${token}`,
    },
  });

  if (!response.ok) {
    const errorBody = await response.text();
    logger.error({ status: response.status, body: errorBody }, "Naver token verification failed");
    throw new Error(`Naver token verification failed: ${response.status}`);
  }

  const data = (await response.json()) as {
    resultcode: string;
    message: string;
    response: { id: string; email?: string; nickname?: string };
  };

  if (data.resultcode !== "00") {
    throw new Error(`Naver API error: ${data.message}`);
  }

  return {
    provider: "naver",
    provider_id: data.response.id,
    email: data.response.email,
    nickname: data.response.nickname,
  };
}

async function verifyAppleToken(token: string): Promise<VerifiedSocialUser> {
  const APPLE_CLIENT_ID = process.env.APPLE_CLIENT_ID || "";

  try {
    const { payload } = await jose.jwtVerify(token, getAppleJWKS(), {
      issuer: "https://appleid.apple.com",
      audience: APPLE_CLIENT_ID,
    });

    if (!payload.sub) {
      throw new Error("Apple token missing sub claim");
    }

    return {
      provider: "apple",
      provider_id: payload.sub,
      email: payload.email as string | undefined,
    };
  } catch (err) {
    const message = err instanceof Error ? err.message : "Unknown error";
    logger.error({ err: message }, "Apple token verification failed");
    throw new Error(`Apple token verification failed: ${message}`);
  }
}

async function verifyGoogleToken(token: string): Promise<VerifiedSocialUser> {
  const GOOGLE_CLIENT_ID = process.env.GOOGLE_CLIENT_ID || "";

  try {
    const { payload } = await jose.jwtVerify(token, getGoogleJWKS(), {
      issuer: ["https://accounts.google.com", "accounts.google.com"],
      audience: GOOGLE_CLIENT_ID,
    });

    if (!payload.sub) {
      throw new Error("Google token missing sub claim");
    }

    return {
      provider: "google",
      provider_id: payload.sub,
      email: payload.email as string | undefined,
      nickname: payload.name as string | undefined,
    };
  } catch (err) {
    const message = err instanceof Error ? err.message : "Unknown error";
    logger.error({ err: message }, "Google token verification failed");
    throw new Error(`Google token verification failed: ${message}`);
  }
}

const verifiers: Record<SocialProvider, (token: string) => Promise<VerifiedSocialUser>> = {
  kakao: verifyKakaoToken,
  naver: verifyNaverToken,
  apple: verifyAppleToken,
  google: verifyGoogleToken,
};

export async function verifySocialToken(
  provider: SocialProvider,
  token: string,
): Promise<VerifiedSocialUser> {
  const verifier = verifiers[provider];
  if (!verifier) {
    throw new Error(`Unsupported social provider: ${provider}`);
  }

  logger.info({ provider }, "Verifying social token");
  return verifier(token);
}
