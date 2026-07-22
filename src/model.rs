use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Item {
    #[serde(rename = "raw")]
    Raw {
        quantity: u64,
        gather_seconds: f64,
    },
    #[serde(rename = "crafted")]
    Crafted {
        quantity: u64,
        materials: Vec<(String, u64)>,
        steps: u64,
        step_seconds: f64,
        outputs: Vec<Output>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Output {
    #[serde(rename = "xp")]
    Xp { amount: f64, skill: String },
    #[serde(rename = "gp")]
    Gp { amount: f64 },
}

pub type Items = HashMap<String, Item>;
