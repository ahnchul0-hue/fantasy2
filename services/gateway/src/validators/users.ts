import { z } from "zod";

export const updateProfileSchema = z.object({
  birth_date: z
    .string()
    .regex(/^\d{4}-\d{2}-\d{2}$/, "Birth date must be YYYY-MM-DD format")
    .nullable()
    .optional(),
  birth_time: z
    .string()
    .regex(/^\d{2}:\d{2}(:\d{2})?$/, "Birth time must be HH:MM or HH:MM:SS format")
    .nullable()
    .optional(),
  birth_type: z.enum(["solar", "lunar"]).default("solar"),
  is_leap_month: z.boolean().default(false),
  gender: z.enum(["male", "female"]).nullable().optional(),
  nickname: z.string().max(100, "Nickname must be 100 characters or less").nullable().optional(),
});

export type UpdateProfileRequest = z.infer<typeof updateProfileSchema>;
