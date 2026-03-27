import { logger } from "../middleware/logger.js";

const BACKEND_URL = process.env.RUST_BACKEND_URL || "http://localhost:8080";
const INTERNAL_KEY = process.env.INTERNAL_API_KEY || "";

interface FindOrCreateUserInput {
  provider: string;
  provider_id: string;
  email?: string;
  nickname?: string;
}

interface UserResponse {
  id: string;
  provider: string;
  provider_id: string;
  email?: string | null;
  nickname?: string | null;
  birth_date?: string | null;
  birth_time?: string | null;
  birth_type?: string;
  is_leap_month?: boolean;
  gender?: string | null;
  subscription_tier: string;
  created_at: string;
  updated_at: string;
}

interface FindOrCreateUserResponse {
  user: UserResponse;
  is_new: boolean;
}

interface GenerateTokensResponse {
  access_token: string;
  refresh_token: string;
  jti: string;
}

interface UpdateProfileInput {
  birth_date?: string | null;
  birth_time?: string | null;
  birth_type?: string;
  is_leap_month?: boolean;
  gender?: string | null;
  nickname?: string | null;
}

class BackendClientError extends Error {
  constructor(
    message: string,
    public readonly statusCode: number,
    public readonly endpoint: string,
  ) {
    super(message);
    this.name = "BackendClientError";
  }
}

function getHeaders(): Record<string, string> {
  return {
    "Content-Type": "application/json",
    "X-Internal-Key": INTERNAL_KEY,
  };
}

async function handleResponse<T>(response: Response, endpoint: string): Promise<T> {
  if (!response.ok) {
    const body = await response.text();
    logger.error(
      { endpoint, status: response.status, body },
      "Backend API error",
    );
    throw new BackendClientError(
      `Backend API error: ${response.status} ${response.statusText}`,
      response.status,
      endpoint,
    );
  }

  return (await response.json()) as T;
}

/**
 * Find or create a user in the Rust backend.
 * Called during social login flow.
 */
export async function findOrCreateUser(
  input: FindOrCreateUserInput,
): Promise<FindOrCreateUserResponse> {
  const endpoint = "/internal/users/find-or-create";
  const url = `${BACKEND_URL}${endpoint}`;

  logger.info({ provider: input.provider }, "Finding or creating user in backend");

  const response = await fetch(url, {
    method: "POST",
    headers: getHeaders(),
    body: JSON.stringify(input),
  });

  return handleResponse<FindOrCreateUserResponse>(response, endpoint);
}

/**
 * Get a user by ID from the Rust backend.
 */
export async function getUserById(userId: string): Promise<UserResponse> {
  const endpoint = `/internal/users/${userId}`;
  const url = `${BACKEND_URL}${endpoint}`;

  const response = await fetch(url, {
    method: "GET",
    headers: getHeaders(),
  });

  return handleResponse<UserResponse>(response, endpoint);
}

/**
 * Update a user's profile in the Rust backend.
 */
export async function updateUserProfile(
  userId: string,
  profile: UpdateProfileInput,
): Promise<UserResponse> {
  const endpoint = `/internal/users/${userId}/profile`;
  const url = `${BACKEND_URL}${endpoint}`;

  logger.info({ userId }, "Updating user profile in backend");

  const response = await fetch(url, {
    method: "PUT",
    headers: getHeaders(),
    body: JSON.stringify(profile),
  });

  return handleResponse<UserResponse>(response, endpoint);
}

/**
 * Generate JWT token pair (access + refresh) from the Rust backend.
 */
export async function generateTokens(
  userId: string,
  provider: string,
  tier: string,
  deviceId: string,
): Promise<GenerateTokensResponse> {
  const endpoint = "/internal/auth/tokens";
  const url = `${BACKEND_URL}${endpoint}`;

  const response = await fetch(url, {
    method: "POST",
    headers: getHeaders(),
    body: JSON.stringify({
      user_id: userId,
      provider,
      tier,
      device_id: deviceId,
    }),
  });

  return handleResponse<GenerateTokensResponse>(response, endpoint);
}

// --- Saju Types ---

interface ManseryeokParams {
  birth_date: string;
  birth_time?: string;
  calendar_type: string;
  is_leap_month?: boolean;
  gender?: string;
}

interface PillarJson {
  stem_hanja: string;
  stem_korean: string;
  stem_element: string;
  branch_hanja: string;
  branch_korean: string;
  branch_element: string;
  ten_god: string | null;
  hidden_stems: HiddenStemJson[];
}

interface HiddenStemJson {
  hanja: string;
  korean: string;
  element: string;
}

interface PillarsJson {
  year: PillarJson;
  month: PillarJson;
  day: PillarJson;
  hour: PillarJson | null;
}

interface LunarDateJson {
  year: number;
  month: number;
  day: number;
  is_leap_month: boolean;
}

interface AnalysisJson {
  day_master: string;
  day_master_element: string;
  element_counts: Record<string, number>;
  element_percentages: Record<string, number>;
  dominant_element: string;
  weakest_element: string;
  ten_gods: Record<string, string>;
}

interface ManseryeokResponse {
  pillars: PillarsJson;
  analysis: AnalysisJson;
  lunar_date: LunarDateJson;
  solar_date: string;
  birth_time: string | null;
  timezone_note: string;
}

interface ReadingParams {
  birth_date: string;
  birth_time?: string;
  calendar_type: string;
  is_leap_month?: boolean;
  gender?: string;
  reading_type: string;
}

interface ReadingResponse {
  saju_data: ManseryeokResponse;
  interpretation: string;
  reading_type: string;
  cached: boolean;
}

// --- Saju API Functions ---

/**
 * Get 만세력 (pillar calculation) from the Rust backend.
 * Returns computed saju pillars and analysis without AI interpretation.
 */
export async function getManseryeok(
  userId: string,
  params: ManseryeokParams,
): Promise<ManseryeokResponse> {
  const queryString = new URLSearchParams(
    Object.entries(params)
      .filter((entry): entry is [string, string | boolean] => entry[1] !== undefined)
      .map(([k, v]): [string, string] => [k, String(v)]),
  ).toString();
  const endpoint = `/internal/saju/manseryeok?${queryString}`;
  const url = `${BACKEND_URL}${endpoint}`;

  logger.info({ userId }, "Requesting manseryeok calculation from backend");

  const response = await fetch(url, {
    method: "GET",
    headers: { ...getHeaders(), "X-User-Id": userId },
  });

  return handleResponse<ManseryeokResponse>(response, endpoint);
}

/**
 * Stream a saju reading via SSE from the Rust backend.
 * Returns raw Response for transparent SSE proxy to client.
 */
export async function streamReading(
  userId: string,
  params: ReadingParams,
): Promise<Response> {
  const queryString = new URLSearchParams(
    Object.entries(params)
      .filter((entry): entry is [string, string | boolean] => entry[1] !== undefined)
      .map(([k, v]): [string, string] => [k, String(v)]),
  ).toString();
  const endpoint = `/internal/saju/reading/stream?${queryString}`;
  const url = `${BACKEND_URL}${endpoint}`;

  logger.info({ userId, readingType: params.reading_type }, "Streaming saju reading from backend");

  const response = await fetch(url, {
    headers: {
      ...getHeaders(),
      "X-User-Id": userId,
      "Accept": "text/event-stream",
    },
  });

  if (!response.ok) {
    const body = await response.text();
    logger.error(
      { endpoint, status: response.status, body },
      "Backend SSE error",
    );
    throw new BackendClientError(
      `Backend SSE error: ${response.status} ${response.statusText}`,
      response.status,
      endpoint,
    );
  }

  return response; // Return raw Response for streaming proxy
}

/**
 * Request a non-streaming saju reading from the Rust backend.
 * Returns the full reading result as JSON.
 */
export async function postReading(
  userId: string,
  params: ReadingParams,
): Promise<ReadingResponse> {
  const endpoint = "/internal/saju/reading";
  const url = `${BACKEND_URL}${endpoint}`;

  logger.info({ userId, readingType: params.reading_type }, "Requesting saju reading from backend");

  const response = await fetch(url, {
    method: "POST",
    headers: { ...getHeaders(), "X-User-Id": userId },
    body: JSON.stringify(params),
  });

  return handleResponse<ReadingResponse>(response, endpoint);
}

export { BackendClientError };
export type {
  UserResponse,
  FindOrCreateUserResponse,
  GenerateTokensResponse,
  UpdateProfileInput,
  ManseryeokParams,
  ManseryeokResponse,
  ReadingParams,
  ReadingResponse,
  PillarsJson,
  PillarJson,
  AnalysisJson,
};
