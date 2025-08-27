use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmitPayload {
    #[serde(default)]
    pub dir: Option<String>,
    pub items: Vec<DownloadItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub url: String,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScriptInfo {
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub icon: Option<String>,
    pub website: Option<String>,
    pub supported_domains: Option<Vec<String>>,
    pub options: Option<Vec<ScriptOption>>,
    pub dir: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScriptOption {
    pub id: String,
    pub r#type: String,
    pub label: String,
    pub description: Option<String>,
    pub required: Option<bool>,
    pub default: Option<serde_json::Value>,
    pub placeholder: Option<String>,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub options: Option<Vec<SelectOption>>,
    pub depends_on: Option<DependsOn>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DependsOn {
    pub option: String,
    pub value: String,
}
