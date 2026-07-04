use chrono::NaiveDate;
use hayashi_plugin_sdk::arrow::array::{ArrayRef, Float64Array, StringArray, StructArray};
use hayashi_plugin_sdk::arrow::datatypes::{DataType, Field};
use hayashi_plugin_sdk::value::HayashiValue;
use hayashi_plugin_sdk::{hayashi_fn, hayashi_plugin};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

// Exposes dynamic library C ABI deallocation hooks.
hayashi_plugin!();

const FRED_BASE: &str = "https://api.stlouisfed.org/fred";

/// Internal: build a Hayashi DataFrame (StructArray) with `date` and `value` columns.
fn build_date_value_df(dates: Vec<String>, values: Vec<f64>) -> ArrayRef {
    let date_array = Arc::new(StringArray::from(dates)) as ArrayRef;
    let value_array = Arc::new(Float64Array::from(values)) as ArrayRef;

    let fields: Vec<(Arc<Field>, ArrayRef)> = vec![
        (Arc::new(Field::new("date", DataType::Utf8, false)), date_array),
        (Arc::new(Field::new("value", DataType::Float64, true)), value_array),
    ];

    Arc::new(StructArray::from(fields))
}

/// Internal: parse a FRED date string (YYYY-MM-DD) into a NaiveDate.
fn parse_fred_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// Internal: convert FRED frequency code to a chrono Duration-like step description.
/// FRED frequency codes: d, w, bw, m, q, sa, a, wem, wemom, etc.
fn frequency_days(freq: &str) -> Option<i64> {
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

/// Internal: filter observations by date range and frequency.
fn filter_observations(
    mut observations: Vec<(String, f64)>,
    start: Option<&str>,
    end: Option<&str>,
    frequency: Option<&str>,
) -> Vec<(String, f64)> {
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

/// Internal: fetch JSON from a FRED endpoint.
fn fetch_fred_json(path: &str, api_key: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let mut url = format!("{}{}", FRED_BASE, path);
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

/// Fetch observations for a FRED series and return a DataFrame with `date` and `value`.
///
/// Example:
/// ```hay
/// let gdp = fred("GDP", api_key="SUA_CHAVE")
/// let gdp = fred("GDP", api_key="SUA_CHAVE", start="2000-01-01", frequency="q")
/// ```
#[hayashi_fn]
pub fn fred(
    series_id: String,
    api_key: String,
    start: Option<String>,
    end: Option<String>,
    frequency: Option<String>,
) -> Result<ArrayRef, String> {
    let mut params = vec![("series_id", series_id.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    if let Some(ref f) = frequency {
        params.push(("frequency", f.as_str()));
    }

    let json = fetch_fred_json("/series/observations", &api_key, &params)?;

    let observations = json["observations"].as_array().ok_or("missing observations")?;

    let mut rows: Vec<(String, f64)> = Vec::with_capacity(observations.len());
    for obs in observations {
        let date = obs["date"].as_str().unwrap_or("").to_string();
        let value = match obs["value"].as_str() {
            Some(".") | None => continue,
            Some(v) => v.parse::<f64>().map_err(|e| format!("invalid value '{}': {}", v, e))?,
        };
        rows.push((date, value));
    }

    let start_ref = start.as_deref();
    let end_ref = end.as_deref();
    let frequency_ref = frequency.as_deref();
    rows = filter_observations(rows, start_ref, end_ref, frequency_ref);

    let (dates, values): (Vec<String>, Vec<f64>) = rows.into_iter().unzip();
    Ok(build_date_value_df(dates, values))
}

/// Search for FRED series by text.
///
/// Returns a DataFrame with `id`, `title`, `frequency`, `units`, and `last_updated`.
#[hayashi_fn]
pub fn fred_search(text: String, api_key: String, limit: Option<i64>) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(10).min(1000).to_string();
    let params = vec![("search_text", text.as_str()), ("limit", limit.as_str())];

    let json = fetch_fred_json("/series/search", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    let mut ids = Vec::new();
    let mut titles = Vec::new();
    let mut frequencies = Vec::new();
    let mut units = Vec::new();
    let mut last_updated = Vec::new();

    for s in series {
        ids.push(s["id"].as_str().unwrap_or("").to_string());
        titles.push(s["title"].as_str().unwrap_or("").to_string());
        frequencies.push(s["frequency"].as_str().unwrap_or("").to_string());
        units.push(s["units"].as_str().unwrap_or("").to_string());
        last_updated.push(s["last_updated"].as_str().unwrap_or("").to_string());
    }

    let id_array = Arc::new(StringArray::from(ids)) as ArrayRef;
    let title_array = Arc::new(StringArray::from(titles)) as ArrayRef;
    let frequency_array = Arc::new(StringArray::from(frequencies)) as ArrayRef;
    let units_array = Arc::new(StringArray::from(units)) as ArrayRef;
    let last_updated_array = Arc::new(StringArray::from(last_updated)) as ArrayRef;

    let fields: Vec<(Arc<Field>, ArrayRef)> = vec![
        (Arc::new(Field::new("id", DataType::Utf8, false)), id_array),
        (Arc::new(Field::new("title", DataType::Utf8, false)), title_array),
        (Arc::new(Field::new("frequency", DataType::Utf8, false)), frequency_array),
        (Arc::new(Field::new("units", DataType::Utf8, false)), units_array),
        (Arc::new(Field::new("last_updated", DataType::Utf8, false)), last_updated_array),
    ];

    Ok(Arc::new(StructArray::from(fields)))
}

/// Fetch metadata for a FRED series.
///
/// Returns a dictionary with `title`, `observation_start`, `observation_end`,
/// `frequency`, `units`, `seasonal_adjustment`, `notes`, and `last_updated`.
#[hayashi_fn]
pub fn fred_info(series_id: String, api_key: String) -> Result<HashMap<String, HayashiValue>, String> {
    let params = vec![("series_id", series_id.as_str())];
    let json = fetch_fred_json("/series", &api_key, &params)?;

    let s = json["seriess"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing series")?;

    let mut info = HashMap::new();
    for (key, value) in [
        ("title", s["title"].as_str()),
        ("observation_start", s["observation_start"].as_str()),
        ("observation_end", s["observation_end"].as_str()),
        ("frequency", s["frequency"].as_str()),
        ("frequency_short", s["frequency_short"].as_str()),
        ("units", s["units"].as_str()),
        ("units_short", s["units_short"].as_str()),
        ("seasonal_adjustment", s["seasonal_adjustment"].as_str()),
        ("seasonal_adjustment_short", s["seasonal_adjustment_short"].as_str()),
        ("last_updated", s["last_updated"].as_str()),
        ("notes", s["notes"].as_str()),
        ("source", s["source"].as_str()),
    ] {
        info.insert(
            key.to_string(),
            HayashiValue::Str(value.unwrap_or("").to_string()),
        );
    }

    Ok(info)
}
