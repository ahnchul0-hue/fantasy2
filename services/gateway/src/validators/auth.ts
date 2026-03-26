import { z } from "zod";

export const loginRequestSchema = z.object({
  provider: z.enum(["kakao", "naver", "apple", "google"]),
  social_token: z.string().min(1, "Social token is required"),
  device_id: z.string().uuid("Device ID must be a valid UUID"),
});

export const refreshRequestSchema = z.object({
  refresh_token: z.string().min(1, "Refresh token is required"),
});

export type LoginRequest = z.infer<typeof loginRequestSchema>;
export type RefreshRequest = z.infer<typeof refreshRequestSchema>;
export type SocialProvider = LoginRequest["provider"];
