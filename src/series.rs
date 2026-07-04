use chrono::NaiveDate;
use hayashi_plugin_sdk::arrow::array::ArrayRef;
use hayashi_plugin_sdk::value::HayashiValue;
use hayashi_plugin_sdk::{hayashi_fn, hayashi_plugin};
use serde_json::Value;
use std::collections::HashMap;

use crate::utils::*;

hayashi_plugin!();

fn fred_observations_impl(
    series_id: String,
    api_key: String,
    start: Option<String>,
    end: Option<String>,
    frequency: Option<String>,
    aggregation_method: Option<String>,
    units: Option<String>,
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
    if let Some(ref a) = aggregation_method {
        params.push(("aggregation_method", a.as_str()));
    }
    if let Some(ref u) = units {
        params.push(("units", u.as_str()));
    }

    let json = fred_request("/series/observations", &api_key, &params)?;
    let observations = json["observations"].as_array().ok_or("missing observations")?;

    let mut rows: Vec<(String, Option<f64>)> = Vec::with_capacity(observations.len());
    for obs in observations {
        let date = json_str(obs, "date");
        let value = match obs["value"].as_str() {
            Some(".") | None => None,
            Some(v) => v.parse::<f64>().ok(),
        };
        rows.push((date, value));
    }

    rows = filter_observations(rows, start.as_deref(), end.as_deref(), frequency.as_deref());

    let (dates, values): (Vec<String>, Vec<Option<f64>>) = rows.into_iter().unzip();
    Ok(build_date_value_df(dates, values))
}

/// Fetch observations for a FRED series and return a DataFrame with `date` and `value`.
#[hayashi_fn]
pub fn fred(
    series_id: String,
    api_key: String,
    start: Option<String>,
    end: Option<String>,
    frequency: Option<String>,
    aggregation_method: Option<String>,
    units: Option<String>,
) -> Result<ArrayRef, String> {
    fred_observations_impl(series_id, api_key, start, end, frequency, aggregation_method, units)
}

/// Alias for `fred()` with full parameter control.
#[hayashi_fn]
pub fn fred_observations(
    series_id: String,
    api_key: String,
    start: Option<String>,
    end: Option<String>,
    frequency: Option<String>,
    aggregation_method: Option<String>,
    units: Option<String>,
) -> Result<ArrayRef, String> {
    fred_observations_impl(series_id, api_key, start, end, frequency, aggregation_method, units)
}

/// Fetch metadata for a FRED series.
#[hayashi_fn]
pub fn fred_info(series_id: String, api_key: String) -> Result<HashMap<String, HayashiValue>, String> {
    let params = vec![("series_id", series_id.as_str())];
    let json = fred_request("/series", &api_key, &params)?;

    let s = json["seriess"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing series")?;

    Ok(json_object_to_dict(s))
}

/// Fetch categories for a FRED series.
#[hayashi_fn]
pub fn fred_categories(series_id: String, api_key: String) -> Result<ArrayRef, String> {
    let params = vec![("series_id", series_id.as_str())];
    let json = fred_request("/series/categories", &api_key, &params)?;
    let categories = json["categories"].as_array().ok_or("missing categories")?;

    let columns = vec![
        ("id", categories.iter().map(|c| json_str(c, "id")).collect()),
        ("name", categories.iter().map(|c| json_str(c, "name")).collect()),
        ("parent_id", categories.iter().map(|c| json_str(c, "parent_id")).collect()),
    ];

    Ok(build_string_df(columns))
}

/// Fetch release for a FRED series.
#[hayashi_fn]
pub fn fred_release(series_id: String, api_key: String) -> Result<HashMap<String, HayashiValue>, String> {
    let params = vec![("series_id", series_id.as_str())];
    let json = fred_request("/series/release", &api_key, &params)?;

    let r = json["releases"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing release")?;

    Ok(json_object_to_dict(r))
}

/// Fetch tags for a FRED series.
#[hayashi_fn]
pub fn fred_tags(series_id: String, api_key: String) -> Result<ArrayRef, String> {
    let params = vec![("series_id", series_id.as_str())];
    let json = fred_request("/series/tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    let columns = vec![
        ("name", tags.iter().map(|t| json_str(t, "name")).collect()),
        ("group_id", tags.iter().map(|t| json_str(t, "group_id")).collect()),
        ("notes", tags.iter().map(|t| json_str(t, "notes")).collect()),
    ];

    Ok(build_string_df(columns))
}

/// Fetch related series for a FRED series.
#[hayashi_fn]
pub fn fred_related(series_id: String, api_key: String, limit: Option<i64>) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(1000).min(1000).to_string();
    let params = vec![
        ("series_id", series_id.as_str()),
        ("limit", limit.as_str()),
    ];
    let json = fred_request("/series/related", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

/// Search for FRED series by text.
#[hayashi_fn]
pub fn fred_search(
    text: String,
    api_key: String,
    limit: Option<i64>,
    start: Option<String>,
    end: Option<String>,
    order_by: Option<String>,
    sort_order: Option<String>,
) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(10).min(1000).to_string();
    let mut params = vec![
        ("search_text", text.as_str()),
        ("limit", limit.as_str()),
    ];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    if let Some(ref o) = order_by {
        params.push(("order_by", o.as_str()));
    }
    if let Some(ref s) = sort_order {
        params.push(("sort_order", s.as_str()));
    }

    let json = fred_request("/series/search", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

/// Search for related tags for a FRED search query.
#[hayashi_fn]
pub fn fred_search_related_tags(
    text: String,
    tag_names: String,
    api_key: String,
    limit: Option<i64>,
) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(10).min(1000).to_string();
    let params = vec![
        ("search_text", text.as_str()),
        ("tag_names", tag_names.as_str()),
        ("limit", limit.as_str()),
    ];
    let json = fred_request("/series/search/related_tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Search tags for a FRED search query.
#[hayashi_fn]
pub fn fred_search_tags(
    text: String,
    api_key: String,
    limit: Option<i64>,
) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(10).min(1000).to_string();
    let params = vec![
        ("search_text", text.as_str()),
        ("limit", limit.as_str()),
    ];
    let json = fred_request("/series/search/tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Fetch vintage dates for a FRED series.
#[hayashi_fn]
pub fn fred_vintage_dates(
    series_id: String,
    api_key: String,
    start: Option<String>,
    end: Option<String>,
) -> Result<ArrayRef, String> {
    let mut params = vec![("series_id", series_id.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/series/vintagedates", &api_key, &params)?;
    let dates = json["vintage_dates"].as_array().ok_or("missing vintage_dates")?;

    let strings: Vec<String> = dates
        .iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string()))
        .collect();

    Ok(build_string_df(vec![("vintage_date", strings)]))
}

/// Fetch recently updated FRED series.
#[hayashi_fn]
pub fn fred_updates(
    api_key: String,
    start: Option<String>,
    end: Option<String>,
    limit: Option<i64>,
) -> Result<ArrayRef, String> {
    let limit = limit.unwrap_or(10).min(1000).to_string();
    let mut params = vec![("limit", limit.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/series/updates", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

/// Convert a list of FRED series JSON objects into a DataFrame.
fn series_list_to_df(series: &[Value]) -> ArrayRef {
    let columns = vec![
        ("id", series.iter().map(|s| json_str(s, "id")).collect()),
        ("title", series.iter().map(|s| json_str(s, "title")).collect()),
        ("frequency", series.iter().map(|s| json_str(s, "frequency")).collect()),
        ("frequency_short", series.iter().map(|s| json_str(s, "frequency_short")).collect()),
        ("units", series.iter().map(|s| json_str(s, "units")).collect()),
        ("units_short", series.iter().map(|s| json_str(s, "units_short")).collect()),
        ("seasonal_adjustment", series.iter().map(|s| json_str(s, "seasonal_adjustment")).collect()),
        ("seasonal_adjustment_short", series.iter().map(|s| json_str(s, "seasonal_adjustment_short")).collect()),
        ("last_updated", series.iter().map(|s| json_str(s, "last_updated")).collect()),
        ("observation_start", series.iter().map(|s| json_str(s, "observation_start")).collect()),
        ("observation_end", series.iter().map(|s| json_str(s, "observation_end")).collect()),
    ];

    build_string_df(columns)
}

/// Convert a list of FRED tag JSON objects into a DataFrame.
fn tags_to_df(tags: &[Value]) -> ArrayRef {
    let columns = vec![
        ("name", tags.iter().map(|t| json_str(t, "name")).collect()),
        ("group_id", tags.iter().map(|t| json_str(t, "group_id")).collect()),
        ("notes", tags.iter().map(|t| json_str(t, "notes")).collect()),
        ("created", tags.iter().map(|t| json_str(t, "created")).collect()),
        ("popularity", tags.iter().map(|t| json_str(t, "popularity")).collect()),
        ("series_count", tags.iter().map(|t| json_str(t, "series_count")).collect()),
    ];

    build_string_df(columns)
}

/// Filter observations by date range and frequency.
fn filter_observations(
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
