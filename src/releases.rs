use hayashi_plugin_sdk::arrow::array::ArrayRef;
use hayashi_plugin_sdk::hayashi_fn;
use hayashi_plugin_sdk::value::HayashiValue;
use serde_json::Value;
use std::collections::HashMap;

use crate::utils::*;

/// Fetch all releases.
/// Options: start, end, limit.
#[hayashi_fn]
pub fn fred_releases(options: HashMap<String, HayashiValue>) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![("limit", limit.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/releases", &api_key, &params)?;
    let releases = json["releases"].as_array().ok_or("missing releases")?;

    Ok(releases_to_df(releases))
}

/// Fetch release dates for all releases.
#[hayashi_fn]
pub fn fred_releases_dates(options: HashMap<String, HayashiValue>) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![("limit", limit.as_str())];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/releases/dates", &api_key, &params)?;
    let dates = json["release_dates"]
        .as_array()
        .ok_or("missing release_dates")?;

    let columns = vec![
        (
            "release_id",
            dates.iter().map(|d| json_str(d, "release_id")).collect(),
        ),
        ("date", dates.iter().map(|d| json_str(d, "date")).collect()),
    ];

    Ok(build_string_df(columns))
}

/// Fetch a release by ID.
#[hayashi_fn]
pub fn fred_release_by_id(release_id: String) -> Result<HashMap<String, HayashiValue>, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("release_id", release_id.as_str())];
    let json = fred_request("/release", &api_key, &params)?;

    let r = json["releases"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing release")?;

    Ok(json_object_to_dict(r))
}

/// Fetch release dates for a specific release.
#[hayashi_fn]
pub fn fred_release_dates(
    release_id: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![
        ("release_id", release_id.as_str()),
        ("limit", limit.as_str()),
    ];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/release/dates", &api_key, &params)?;
    let dates = json["release_dates"]
        .as_array()
        .ok_or("missing release_dates")?;

    let columns = vec![
        (
            "release_id",
            dates.iter().map(|d| json_str(d, "release_id")).collect(),
        ),
        ("date", dates.iter().map(|d| json_str(d, "date")).collect()),
    ];

    Ok(build_string_df(columns))
}

/// Fetch series for a release.
#[hayashi_fn]
pub fn fred_release_series(
    release_id: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let start = opt_str(&options, "start");
    let end = opt_str(&options, "end");
    let mut params = vec![
        ("release_id", release_id.as_str()),
        ("limit", limit.as_str()),
    ];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/release/series", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

/// Fetch sources for a release.
#[hayashi_fn]
pub fn fred_release_sources(release_id: String) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("release_id", release_id.as_str())];
    let json = fred_request("/release/sources", &api_key, &params)?;
    let sources = json["sources"].as_array().ok_or("missing sources")?;

    Ok(sources_to_df(sources))
}

/// Fetch tags for a release.
#[hayashi_fn]
pub fn fred_release_tags(release_id: String) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("release_id", release_id.as_str())];
    let json = fred_request("/release/tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Fetch related tags for a release.
#[hayashi_fn]
pub fn fred_release_related_tags(
    release_id: String,
    tag_names: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let params = vec![
        ("release_id", release_id.as_str()),
        ("tag_names", tag_names.as_str()),
        ("limit", limit.as_str()),
    ];
    let json = fred_request("/release/related_tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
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
