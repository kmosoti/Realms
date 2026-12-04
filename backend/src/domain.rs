use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::error::{Error, Result};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    pub id: String,
    pub label: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub id: String,
    pub source_id: String,
    pub source_uri: Option<String>,
    pub content: String,
}
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "lowercase",
    deny_unknown_fields
)]
pub enum Value {
    Entity(String),
    Text(String),
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    pub id: String,
    pub subject: String,
    pub predicate: String,
    pub value: Value,
    pub author: String,
    pub evidence: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Monograph {
    pub id: String,
    pub title: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publish {
    pub id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub expected_head: Option<String>,
    pub narrative: String,
    pub assertions: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Out,
    In,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub direction: Direction,
    pub after: Option<i64>,
    pub limit: Option<u16>,
}
pub fn id(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Error::Invalid(
            "IDs require 1–128 ASCII letters, digits, hyphens or underscores".into(),
        ));
    }
    Ok(())
}
pub fn label(value: &str, field: &str, limit: usize) -> Result<()> {
    if value.trim().is_empty() || value.len() > limit {
        return Err(Error::Invalid(format!(
            "invalid {field} (maximum {limit} bytes)"
        )));
    }
    Ok(())
}
pub fn refs(values: &[String], max: usize) -> Result<()> {
    if values.len() > max {
        return Err(Error::Invalid(format!(
            "at most {max} references permitted"
        )));
    }
    let mut seen = HashSet::with_capacity(values.len());
    for value in values {
        id(value)?;
        if !seen.insert(value) {
            return Err(Error::Invalid(format!("duplicate reference {value}")));
        }
    }
    Ok(())
}
