use chrono::NaiveDate;
use hayashi_plugin_sdk::arrow::array::{ArrayRef, Float64Array, StringArray, StructArray};
use hayashi_plugin_sdk::arrow::datatypes::{DataType, Field};
use hayashi_plugin_sdk::hayashi_fn;
use hayashi_plugin_sdk::value::HayashiValue;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

static GLOBAL_API_KEY: OnceLock<Mutex<String>> = OnceLock::new();

fn global_api_key() -> &'static Mutex<String> {
    GLOBAL_API_KEY.get_or_init(|| Mutex::new(String::new()))
}

/// Set the global FRED API key for the session.
#[hayashi_fn]
pub fn set_apikey(key: String) {
    let mut guard = global_api_key().lock().unwrap();
    *guard = key;
}

pub fn frequency_days(freq: &str) -> Option<i64> {
    match freq.to_lowercase().as_str() {
        "d" => Some(1),
        "w" | "wem" | "wemom" | "wesu" | "weth" | "wefr" => Some(7),
        "bw" => Some(14),
        "m" => Some(30),
        "q" | "sa" => Some(90),
        "a" => Some(365),
        _ => None,
    }
}

pub fn filter_observations(
    mut observations: Vec<(String, Option<f64>)>,
    start: Option<&str>,
    end: Option<&str>,
    frequency: Option<&str>,
) -> Vec<(String, Option<f64>)> {
    if let Some(s) = start {
        if let Some(start_date) = parse_fred_date(s) {
            observations.retain(|(d, _)| {
                parse_fred_date(d)
                    .map(|date| date >= start_date)
                    .unwrap_or(false)
            });
        }
    }

    if let Some(e) = end {
        if let Some(end_date) = parse_fred_date(e) {
            observations.retain(|(d, _)| {
                parse_fred_date(d)
                    .map(|date| date <= end_date)
                    .unwrap_or(false)
            });
        }
    }

    if let Some(freq) = frequency {
        if let Some(step_days) = frequency_days(freq) {
            let mut last_date: Option<NaiveDate> = None;
            observations.retain(|(d, _)| {
                let Some(date) = parse_fred_date(d) else {
                    return false;
                };
                match last_date {
                    Some(last) => {
                        if (date - last).num_days() >= step_days {
                            last_date = Some(date);
                            true
                        } else {
                            false
                        }
                    }
                    None => {
                        last_date = Some(date);
                        true
                    }
                }
            });
        }
    }

    observations
}

pub const FRED_BASE: &str = "https://api.stlouisfed.org/fred";

/// Resolve API key from argument, global state, or environment variable `FRED_API_KEY`.
pub fn resolve_api_key(api_key: &str) -> Result<String, String> {
    if !api_key.is_empty() {
        return Ok(api_key.to_string());
    }
    let global = global_api_key().lock().unwrap();
    if !global.is_empty() {
        return Ok(global.clone());
    }
    drop(global);
    std::env::var("FRED_API_KEY").map_err(|_| {
        "FRED_API_KEY not provided: set it via set_apikey(), pass it as an argument, or set the FRED_API_KEY environment variable".to_string()
    })
}

/// Generic FRED JSON request.
pub fn fred_request(
    endpoint: &str,
    api_key: &str,
    params: &[(&str, &str)],
) -> Result<Value, String> {
    let mut url = format!("{}{}", FRED_BASE, endpoint);
    url.push_str("?api_key=");
    url.push_str(api_key);
    url.push_str("&file_type=json");
    for (k, v) in params {
        url.push('&');
        url.push_str(k);
        url.push('=');
        url.push_str(v);
    }

    let response = ureq::get(&url)
        .call()
        .map_err(|e| format!("FRED request failed: {}", e))?;

    let json: Value = response
        .into_json()
        .map_err(|e| format!("FRED JSON parse failed: {}", e))?;

    Ok(json)
}

/// Build a DataFrame from two columns: date and value.
pub fn build_date_value_df(dates: Vec<String>, values: Vec<Option<f64>>) -> ArrayRef {
    let date_array = Arc::new(StringArray::from(dates)) as ArrayRef;
    let value_array = Arc::new(Float64Array::from(values)) as ArrayRef;

    let fields: Vec<(Arc<Field>, ArrayRef)> = vec![
        (
            Arc::new(Field::new("date", DataType::Utf8, false)),
            date_array,
        ),
        (
            Arc::new(Field::new("value", DataType::Float64, true)),
            value_array,
        ),
    ];

    Arc::new(StructArray::from(fields))
}

/// Build a DataFrame from a list of named string columns.
pub fn build_string_df(columns: Vec<(&str, Vec<String>)>) -> ArrayRef {
    let fields: Vec<(Arc<Field>, ArrayRef)> = columns
        .into_iter()
        .map(|(name, values)| {
            let array = Arc::new(StringArray::from(values)) as ArrayRef;
            (Arc::new(Field::new(name, DataType::Utf8, false)), array)
        })
        .collect();

    Arc::new(StructArray::from(fields))
}

/// Build a DataFrame from a list of named columns with mixed types (string only here).
pub fn build_mixed_df(columns: Vec<(String, Vec<HayashiValue>)>) -> Result<ArrayRef, String> {
    let mut fields: Vec<(Arc<Field>, ArrayRef)> = Vec::new();

    for (name, values) in columns {
        let array: ArrayRef = match values.first() {
            Some(HayashiValue::Float(_)) => {
                let nums: Vec<Option<f64>> = values
                    .into_iter()
                    .map(|v| match v {
                        HayashiValue::Float(f) => Some(f),
                        _ => None,
                    })
                    .collect();
                Arc::new(Float64Array::from(nums)) as ArrayRef
            }
            _ => {
                let strings: Vec<String> = values
                    .into_iter()
                    .map(|v| match v {
                        HayashiValue::Str(s) => s,
                        _ => String::new(),
                    })
                    .collect();
                Arc::new(StringArray::from(strings)) as ArrayRef
            }
        };
        fields.push((Arc::new(Field::new(&name, DataType::Utf8, true)), array));
    }

    Ok(Arc::new(StructArray::from(fields)))
}

/// Parse a FRED date string (YYYY-MM-DD).
pub fn parse_fred_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// Extract JSON string field or empty string.
pub fn json_str(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or("").to_string()
}

/// Extract optional JSON string field.
pub fn json_opt_str(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(|s| s.to_string())
}

/// Extract JSON integer field as i64.
pub fn json_i64(value: &Value, key: &str) -> Option<i64> {
    value[key].as_i64()
}

/// Convert a JSON array of objects into a Hayashi dictionary (HashMap).
pub fn json_object_to_dict(value: &Value) -> HashMap<String, HayashiValue> {
    let mut dict = HashMap::new();
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            dict.insert(k.clone(), json_value_to_hayashi(v));
        }
    }
    dict
}

/// Extract string option from a Hayashi options dict.
pub fn opt_str(opts: &HashMap<String, HayashiValue>, key: &str) -> Option<String> {
    match opts.get(key) {
        Some(HayashiValue::Str(s)) => Some(s.clone()),
        Some(HayashiValue::Int(i)) => Some(i.to_string()),
        Some(HayashiValue::Float(f)) => Some(f.to_string()),
        _ => None,
    }
}

/// Extract i64 option from a Hayashi options dict.
pub fn opt_i64(opts: &HashMap<String, HayashiValue>, key: &str) -> Option<i64> {
    match opts.get(key) {
        Some(HayashiValue::Int(i)) => Some(*i),
        Some(HayashiValue::Float(f)) => Some(*f as i64),
        Some(HayashiValue::Str(s)) => s.parse::<i64>().ok(),
        _ => None,
    }
}

/// Convert a JSON value into a HayashiValue.
pub fn json_value_to_hayashi(value: &Value) -> HayashiValue {
    match value {
        Value::Null => HayashiValue::Str(String::new()),
        Value::Bool(b) => HayashiValue::Str(b.to_string()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                HayashiValue::Int(i)
            } else {
                HayashiValue::Float(n.as_f64().unwrap_or(0.0))
            }
        }
        Value::String(s) => HayashiValue::Str(s.clone()),
        Value::Array(arr) => HayashiValue::List(arr.iter().map(json_value_to_hayashi).collect()),
        Value::Object(_) => HayashiValue::Dict(json_object_to_dict(value)),
    }
}
