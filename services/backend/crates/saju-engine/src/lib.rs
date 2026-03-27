//! 사주 Engine - Deterministic 만세력 calculation and AI orchestration
//!
//! This crate is the computational heart of the saju system.
//! It performs deterministic 사주 calculations and constructs
//! structured prompts for AI interpretation.
//!
//! # Module Structure
//! - `calendar`: 만세력 (ten-thousand-year calendar) lookup and conversion
//! - `pillars`: 사주팔자 (four pillars) computation
//! - `cycles`: 대운/세운/월운/일운 fortune cycle calculations
//! - `analysis`: 오행/십신/신살 analysis
//! - `prompts`: Claude prompt template system
//! - `ai`: Claude API client and response parsing

pub mod ai;
pub mod analysis;
pub mod calendar;
pub mod cycles;
pub mod pillars;
pub mod prompts;
