use hayashi_plugin_sdk::arrow::array::ArrayRef;
use hayashi_plugin_sdk::hayashi_fn;
use hayashi_plugin_sdk::value::HayashiValue;
use serde_json::Value;
use std::collections::HashMap;

use crate::utils::*;

/// Fetch all FRED tags.
#[hayashi_fn]
pub fn fred_tags_list(options: HashMap<String, HayashiValue>) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let tag_names = opt_str(&options, "tag_names");
    let search_text = opt_str(&options, "search_text");
    let mut params = vec![("limit", limit.as_str())];
    if let Some(ref t) = tag_names {
        params.push(("tag_names", t.as_str()));
    }
    if let Some(ref s) = search_text {
        params.push(("search_text", s.as_str()));
    }
    let json = fred_request("/tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Fetch related tags for a set of tags.
#[hayashi_fn]
pub fn fred_related_tags(
    tag_names: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let search_text = opt_str(&options, "search_text");
    let mut params = vec![("tag_names", tag_names.as_str()), ("limit", limit.as_str())];
    if let Some(ref s) = search_text {
        params.push(("search_text", s.as_str()));
    }
    let json = fred_request("/related_tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Fetch series matching a set of tags.
#[hayashi_fn]
pub fn fred_tags_series(
    tag_names: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![("tag_names", tag_names.as_str()), ("limit", limit.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/tags/series", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

fn tags_to_df(tags: &[Value]) -> ArrayRef {
    let columns = vec![
        ("name", tags.iter().map(|t| json_str(t, "name")).collect()),
        (
            "group_id",
            tags.iter().map(|t| json_str(t, "group_id")).collect(),
        ),
        ("notes", tags.iter().map(|t| json_str(t, "notes")).collect()),
        (
            "created",
            tags.iter().map(|t| json_str(t, "created")).collect(),
        ),
        (
            "popularity",
            tags.iter().map(|t| json_str(t, "popularity")).collect(),
        ),
        (
            "series_count",
            tags.iter().map(|t| json_str(t, "series_count")).collect(),
        ),
    ];

    build_string_df(columns)
}

fn series_list_to_df(series: &[Value]) -> ArrayRef {
    let columns = vec![
        ("id", series.iter().map(|s| json_str(s, "id")).collect()),
        (
            "title",
            series.iter().map(|s| json_str(s, "title")).collect(),
        ),
        (
            "frequency",
            series.iter().map(|s| json_str(s, "frequency")).collect(),
        ),
        (
            "frequency_short",
            series
                .iter()
                .map(|s| json_str(s, "frequency_short"))
                .collect(),
        ),
        (
            "units",
            series.iter().map(|s| json_str(s, "units")).collect(),
        ),
        (
            "units_short",
            series.iter().map(|s| json_str(s, "units_short")).collect(),
        ),
        (
            "seasonal_adjustment",
            series
                .iter()
                .map(|s| json_str(s, "seasonal_adjustment"))
                .collect(),
        ),
        (
            "seasonal_adjustment_short",
            series
                .iter()
                .map(|s| json_str(s, "seasonal_adjustment_short"))
                .collect(),
        ),
        (
            "last_updated",
            series.iter().map(|s| json_str(s, "last_updated")).collect(),
        ),
        (
            "observation_start",
            series
                .iter()
                .map(|s| json_str(s, "observation_start"))
                .collect(),
        ),
        (
            "observation_end",
            series
                .iter()
                .map(|s| json_str(s, "observation_end"))
                .collect(),
        ),
    ];

    build_string_df(columns)
}
