//! Prompt template system for Claude AI
//! - Composable prompt modules per reading type
//! - 사주 context injection (pillars, 오행, 십신)
//! - Version tracking for A/B testing

pub mod types;
pub mod system_prompt;
pub mod data_module;
pub mod instruction_module;
pub mod builder;

pub use builder::PromptBuilder;
pub use types::{BuiltPrompt, ReadingType};
