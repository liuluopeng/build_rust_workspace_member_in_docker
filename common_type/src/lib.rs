use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct RequestStruct {
    pub name: String,
    pub value: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResponseStruct {
    pub status: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
}
