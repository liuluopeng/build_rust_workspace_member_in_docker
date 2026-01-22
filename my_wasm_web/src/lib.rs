use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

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

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {name}!"));
}

#[wasm_bindgen]
pub async fn call_api(name: &str, value: u32) -> Result<String, JsValue> {
    let client = reqwest::Client::new();
    let request = RequestStruct {
        name: name.to_string(),
        value,
    };

    match client
        .post("http://localhost:3000/api/process")
        .json(&request)
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<ResponseStruct>().await {
                    Ok(data) => {
                        let result = serde_json::to_string(&data)
                            .map_err(|e| JsValue::from_str(&e.to_string()))?;
                        Ok(result)
                    }
                    Err(e) => Err(JsValue::from_str(&format!(
                        "Failed to parse response: {}",
                        e
                    ))),
                }
            } else {
                Err(JsValue::from_str(&format!(
                    "API request failed with status: {}",
                    response.status()
                )))
            }
        }
        Err(e) => Err(JsValue::from_str(&format!("Request failed: {}", e))),
    }
}
