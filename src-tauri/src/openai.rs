use std::fs;

use anyhow::Context;
use base64::Engine;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde_json::json;

use crate::{errors::{AppError, AppResult}, models::AIOptimizeInput};

const OPENAI_SERVICE: &str = "co.screensniper.app";
const OPENAI_SERVICE_LEGACY: &str = "co.snapdock.toolbar";
const OPENAI_ACCOUNT: &str = "openai_api_key";

pub fn set_api_key(api_key: &str) -> AppResult<()> {
    write_api_key(OPENAI_SERVICE, api_key)
}

pub fn api_key_status() -> AppResult<bool> {
    Ok(read_api_key().is_ok())
}

pub async fn run_ai(input: &AIOptimizeInput, capture_path: Option<&str>) -> AppResult<String> {
    let api_key = read_api_key()?;
    let model = input.model.clone().unwrap_or_else(|| "gpt-4.1-mini".to_string());

    let payload = match input.mode.as_str() {
        "prompt_optimize" => {
            let prompt = input
                .prompt
                .as_ref()
                .ok_or_else(|| AppError::InvalidInput("prompt is required for prompt_optimize".to_string()))?;

            json!({
                "model": model,
                "input": [
                    {
                        "role": "system",
                        "content": [
                            {
                                "type": "input_text",
                                "text": "You are a prompt optimizer. Rewrite user prompts to be concise, specific, and execution-ready."
                            }
                        ]
                    },
                    {
                        "role": "user",
                        "content": [
                            {
                                "type": "input_text",
                                "text": prompt
                            }
                        ]
                    }
                ]
            })
        }
        "image_to_text" => {
            let image_path = capture_path.ok_or_else(|| {
                AppError::InvalidInput("capture_id with a valid image is required for image_to_text".to_string())
            })?;

            let bytes = fs::read(image_path)
                .with_context(|| format!("failed to read image for OCR: {image_path}"))?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            let image_url = format!("data:image/png;base64,{encoded}");

            json!({
                "model": model,
                "input": [
                    {
                        "role": "user",
                        "content": [
                            {
                                "type": "input_text",
                                "text": "Extract all visible text from this screenshot and return clean plain text."
                            },
                            {
                                "type": "input_image",
                                "image_url": image_url
                            }
                        ]
                    }
                ]
            })
        }
        other => {
            return Err(AppError::InvalidInput(format!(
                "unsupported ai mode: {other}"
            )));
        }
    };

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.openai.com/v1/responses")
        .header(AUTHORIZATION, format!("Bearer {api_key}"))
        .header(CONTENT_TYPE, "application/json")
        .json(&payload)
        .send()
        .await
        .context("failed to request OpenAI responses endpoint")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_else(|_| "<no body>".to_string());
        return Err(AppError::Operation(format!(
            "OpenAI request failed ({status}): {body}"
        )));
    }

    let value: serde_json::Value = response
        .json()
        .await
        .context("failed to parse OpenAI response json")?;

    let output_text = value
        .get("output_text")
        .and_then(|node| node.as_str())
        .map(ToOwned::to_owned)
        .or_else(|| {
            value
                .get("output")
                .and_then(|output| output.as_array())
                .and_then(|arr| arr.first())
                .and_then(|entry| entry.get("content"))
                .and_then(|content| content.as_array())
                .and_then(|arr| arr.first())
                .and_then(|entry| entry.get("text"))
                .and_then(|text| text.as_str())
                .map(ToOwned::to_owned)
        })
        .ok_or_else(|| AppError::Operation("OpenAI response did not include text output".to_string()))?;

    Ok(output_text)
}

fn read_api_key() -> AppResult<String> {
    let key = read_api_key_for_service(OPENAI_SERVICE)
        .or_else(|primary_error| match read_api_key_for_service(OPENAI_SERVICE_LEGACY) {
            Ok(legacy_key) => {
                let _ = write_api_key(OPENAI_SERVICE, &legacy_key);
                Ok(legacy_key)
            }
            Err(_) => Err(primary_error),
        })?;

    if key.trim().is_empty() {
        return Err(AppError::Operation("OpenAI key is empty".to_string()));
    }

    Ok(key)
}

fn write_api_key(service: &str, api_key: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(service, OPENAI_ACCOUNT)
        .map_err(|error| AppError::Operation(format!("keyring init failed: {error}")))?;

    entry
        .set_password(api_key)
        .map_err(|error| AppError::Operation(format!("failed to store OpenAI key: {error}")))?;

    Ok(())
}

fn read_api_key_for_service(service: &str) -> AppResult<String> {
    let entry = keyring::Entry::new(service, OPENAI_ACCOUNT)
        .map_err(|error| AppError::Operation(format!("keyring init failed: {error}")))?;

    entry
        .get_password()
        .map_err(|error| AppError::Operation(format!("OpenAI key not configured: {error}")))
}
