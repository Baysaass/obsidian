//! Receipt and bank-statement recognition.
//!
//! Uses the OpenAI Responses API with Structured Outputs when `OPENAI_API_KEY` is set,
//! otherwise forwards the file to the optional RapidOCR service (`OCR_SERVICE_URL`).
//! Both paths return the same JSON shape the handlers already consume:
//!   receipt:   { merchant, total, receipt_date?, source, category, items: [{ name, qty, price, category }] }
//!   statement: { items: [{ date, time, tx_type, amount_cents, comment, counterparty_account, category_name }] }

use base64::Engine;
use serde_json::{json, Value};

use crate::models::CategoryItem;
use crate::AppState;

#[derive(Clone, Debug)]
pub struct OpenAi {
    pub api_key: String,
    pub model: String,
    pub reasoning_effort: String,
    pub base_url: String,
}

impl OpenAi {
    pub fn from_env() -> Option<Self> {
        let api_key = std::env::var("OPENAI_API_KEY").ok()?.trim().to_string();
        if api_key.is_empty() {
            return None;
        }
        let var = |k: &str, d: &str| {
            std::env::var(k)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| d.to_string())
        };
        Some(Self {
            api_key,
            model: var("OPENAI_MODEL", "gpt-6-luna"),
            reasoning_effort: var("OPENAI_REASONING_EFFORT", "low"),
            base_url: var("OPENAI_BASE_URL", "https://api.openai.com/v1")
                .trim_end_matches('/')
                .to_string(),
        })
    }
}

fn mime_for(file_name: &str, bytes: &[u8]) -> &'static str {
    let lower = file_name.to_lowercase();
    if bytes.starts_with(b"%PDF") || lower.ends_with(".pdf") {
        "application/pdf"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) || lower.ends_with(".png") {
        "image/png"
    } else if bytes.starts_with(b"RIFF") || lower.ends_with(".webp") {
        "image/webp"
    } else if bytes.starts_with(b"GIF8") || lower.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

/// Builds the file part of the request: images as input_image, PDFs as input_file.
fn file_content(file_name: &str, bytes: &[u8]) -> Value {
    let mime = mime_for(file_name, bytes);
    let data_url = format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    );
    if mime == "application/pdf" {
        json!({ "type": "input_file", "filename": file_name, "file_data": data_url })
    } else {
        json!({ "type": "input_image", "image_url": data_url, "detail": "high" })
    }
}

fn names_for(cats: &[CategoryItem], cat_type: i64) -> Vec<String> {
    let mut names: Vec<String> = cats
        .iter()
        .filter(|c| c.cat_type == cat_type && c.parent_id != "0" && c.visible)
        .map(|c| c.name.clone())
        .collect();
    if names.is_empty() {
        names.push(if cat_type == 1 { "Бусад орлого" } else { "Хүнс" }.to_string());
    }
    names
}

/// Calls the Responses API with a strict JSON schema and returns the parsed object.
async fn call_openai(
    state: &AppState,
    ai: &OpenAi,
    schema_name: &str,
    schema: Value,
    instructions: &str,
    file_name: &str,
    bytes: &[u8],
) -> Result<Value, String> {
    let mut body = json!({
        "model": ai.model,
        "instructions": instructions,
        "input": [{
            "role": "user",
            "content": [
                { "type": "input_text", "text": "Extract the data from this document." },
                file_content(file_name, bytes)
            ]
        }],
        "text": {
            "format": { "type": "json_schema", "name": schema_name, "strict": true, "schema": schema }
        },
        "store": false
    });
    if ai.reasoning_effort != "default" {
        body["reasoning"] = json!({ "effort": ai.reasoning_effort });
    }

    let resp = state
        .client
        .post(format!("{}/responses", ai.base_url))
        .bearer_auth(&ai.api_key)
        .timeout(std::time::Duration::from_secs(55))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("OpenAI холболт амжилтгүй: {e}"))?;
    let status = resp.status();
    let payload: Value = resp.json().await.unwrap_or_else(|_| json!({}));
    if !status.is_success() {
        let msg = payload["error"]["message"].as_str().unwrap_or("unknown error");
        return Err(format!("OpenAI алдаа ({status}): {msg}"));
    }

    // The answer is the output_text part of the message item (reasoning items come first).
    let text = payload["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "message")
        .flat_map(|item| item["content"].as_array().cloned().unwrap_or_default())
        .find_map(|c| {
            if c["type"] == "refusal" {
                return Some(Err("OpenAI баримтыг уншихаас татгалзлаа".to_string()));
            }
            c["text"].as_str().map(|t| Ok(t.to_string()))
        })
        .unwrap_or_else(|| Err("OpenAI хариу хоосон байна".to_string()))?;
    serde_json::from_str(&text).map_err(|e| format!("OpenAI хариуг задлах боломжгүй: {e}"))
}

async fn forward_to_ocr_service(
    state: &AppState,
    path: &str,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<Value, String> {
    if state.ocr_url.is_empty() {
        return Err("Баримт таних тохируулаагүй байна (OPENAI_API_KEY эсвэл OCR_SERVICE_URL)".into());
    }
    let part = reqwest::multipart::Part::bytes(bytes).file_name(file_name.to_string());
    let form = reqwest::multipart::Form::new().part("file", part);
    match state
        .client
        .post(format!("{}/{path}", state.ocr_url))
        .multipart(form)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => Ok(resp.json().await.unwrap_or_else(|_| json!({}))),
        _ => Err("OCR сервис ажиллахгүй байна".into()),
    }
}

/// A receipt photo (or single-receipt PDF) → merchant, date, line items, total.
pub async fn parse_receipt(
    state: &AppState,
    file_name: &str,
    bytes: Vec<u8>,
    cats: &[CategoryItem],
) -> Result<Value, String> {
    let Some(ai) = state.openai.as_ref() else {
        return forward_to_ocr_service(state, "parse", file_name, bytes).await;
    };
    let expense = names_for(cats, 2);
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["merchant", "receipt_date", "total", "category", "items"],
        "properties": {
            "merchant": { "type": "string", "description": "Store or company name as printed" },
            "receipt_date": {
                "type": ["string", "null"],
                "description": "Purchase date and time as 'YYYY-MM-DD HH:MM', null if not printed"
            },
            "total": { "type": "integer", "description": "Grand total paid, whole MNT" },
            "category": { "type": "string", "enum": expense },
            "items": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["name", "qty", "price", "category"],
                    "properties": {
                        "name": { "type": "string" },
                        "qty": { "type": "integer", "description": "Quantity, at least 1" },
                        "price": { "type": "integer", "description": "Unit price, whole MNT" },
                        "category": { "type": "string", "enum": expense }
                    }
                }
            }
        }
    });
    let instructions = "You read Mongolian shop receipts (often from e-barimt / НӨАТ printers). \
        Return the merchant, purchase date-time, grand total and every purchased line item. \
        Amounts are Mongolian tögrög as whole numbers (drop decimals, commas and the ₮ sign). \
        Ignore VAT/НХАТ summary lines, lottery codes, QR text and change given. \
        Keep item names as printed (Cyrillic). Pick the closest category for each item and for the whole receipt.";
    let mut parsed = call_openai(state, ai, "receipt", schema, instructions, file_name, &bytes).await?;
    parsed["source"] = json!(format!("AI · {}", ai.model));
    Ok(parsed)
}

/// A bank statement (PDF or screenshot) → one row per transaction.
pub async fn parse_statement(
    state: &AppState,
    file_name: &str,
    bytes: Vec<u8>,
    cats: &[CategoryItem],
) -> Result<Value, String> {
    let Some(ai) = state.openai.as_ref() else {
        return forward_to_ocr_service(state, "parse_statement", file_name, bytes).await;
    };
    let mut all_names = names_for(cats, 2);
    all_names.extend(names_for(cats, 1));
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["items"],
        "properties": {
            "items": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["date", "time", "tx_type", "amount", "comment", "counterparty_account", "category_name"],
                    "properties": {
                        "date": { "type": "string", "description": "YYYY-MM-DD" },
                        "time": { "type": "string", "description": "HH:MM, '12:00' if not shown" },
                        "tx_type": { "type": "string", "enum": ["income", "expense"] },
                        "amount": { "type": "integer", "description": "Absolute amount, whole MNT" },
                        "comment": { "type": "string", "description": "Transaction description as printed" },
                        "counterparty_account": { "type": "string", "description": "Other party's account number, '' if none" },
                        "category_name": { "type": "string", "enum": all_names }
                    }
                }
            }
        }
    });
    let instructions = "You read Mongolian bank statements (Khan Bank, Golomt, TDB, XacBank, State Bank). \
        Return one item per transaction row, in the order printed. Credits/incoming are 'income', \
        debits/outgoing are 'expense'. Amounts are whole tögrög without sign. Skip opening/closing balance \
        and summary rows. Keep descriptions as printed and choose the closest category.";
    let mut parsed = call_openai(state, ai, "statement", schema, instructions, file_name, &bytes).await?;
    if let Some(items) = parsed["items"].as_array_mut() {
        for it in items {
            let amount = it["amount"].as_i64().unwrap_or(0).abs();
            it["amount_cents"] = json!(amount * 100);
        }
    }
    Ok(parsed)
}
