use hayashi_plugin_sdk::arrow::array::ArrayRef;
use hayashi_plugin_sdk::hayashi_fn;
use hayashi_plugin_sdk::value::HayashiValue;
use serde_json::Value;
use std::collections::HashMap;

use crate::utils::*;

/// Fetch all sources.
#[hayashi_fn]
pub fn fred_sources(options: HashMap<String, HayashiValue>) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let params = vec![("limit", limit.as_str())];
    let json = fred_request("/sources", &api_key, &params)?;
    let sources = json["sources"].as_array().ok_or("missing sources")?;

    Ok(sources_to_df(sources))
}

/// Fetch a source by ID.
#[hayashi_fn]
pub fn fred_source(source_id: String) -> Result<HashMap<String, HayashiValue>, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("source_id", source_id.as_str())];
    let json = fred_request("/source", &api_key, &params)?;

    let s = json["sources"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing source")?;

    Ok(json_object_to_dict(s))
}

/// Fetch releases for a source.
#[hayashi_fn]
pub fn fred_source_releases(
    source_id: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![("source_id", source_id.as_str()), ("limit", limit.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/source/releases", &api_key, &params)?;
    let releases = json["releases"].as_array().ok_or("missing releases")?;

    Ok(releases_to_df(releases))
}

fn sources_to_df(sources: &[Value]) -> ArrayRef {
    let columns = vec![
        ("id", sources.iter().map(|s| json_str(s, "id")).collect()),
        (
            "realtime_start",
            sources
                .iter()
                .map(|s| json_str(s, "realtime_start"))
                .collect(),
        ),
        (
            "realtime_end",
            sources
                .iter()
                .map(|s| json_str(s, "realtime_end"))
                .collect(),
        ),
        (
            "name",
            sources.iter().map(|s| json_str(s, "name")).collect(),
        ),
        (
            "link",
            sources.iter().map(|s| json_str(s, "link")).collect(),
        ),
    ];

    build_string_df(columns)
}

fn releases_to_df(releases: &[Value]) -> ArrayRef {
    let columns = vec![
        ("id", releases.iter().map(|r| json_str(r, "id")).collect()),
        (
            "realtime_start",
            releases
                .iter()
                .map(|r| json_str(r, "realtime_start"))
                .collect(),
        ),
        (
            "realtime_end",
            releases
                .iter()
                .map(|r| json_str(r, "realtime_end"))
                .collect(),
        ),
        (
            "name",
            releases.iter().map(|r| json_str(r, "name")).collect(),
        ),
        (
            "press_release",
            releases
                .iter()
                .map(|r| json_str(r, "press_release"))
                .collect(),
        ),
        (
            "link",
            releases.iter().map(|r| json_str(r, "link")).collect(),
        ),
    ];

    build_string_df(columns)
}
