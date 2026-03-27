//! 사주 analysis module
//! - 십신 (Ten Gods) relationship analysis
//! - 오행 (Five Elements) balance analysis
//! - 지장간 (Hidden Stems) lookup
//! - 신강/신약 (Day Master Strength) determination
//! - 용신 (Favorable Element) identification

pub mod types;
pub mod ten_gods;

pub use types::*;
pub use ten_gods::{analyze_ten_gods, determine_ten_god, element_relation, generates, controls};
