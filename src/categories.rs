use hayashi_plugin_sdk::arrow::array::ArrayRef;
use hayashi_plugin_sdk::hayashi_fn;
use hayashi_plugin_sdk::value::HayashiValue;
use serde_json::Value;
use std::collections::HashMap;

use crate::utils::*;

/// Fetch a category by ID.
#[hayashi_fn]
pub fn fred_category(category_id: String) -> Result<HashMap<String, HayashiValue>, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("category_id", category_id.as_str())];
    let json = fred_request("/category", &api_key, &params)?;

    let c = json["categories"]
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or("missing category")?;

    Ok(json_object_to_dict(c))
}

/// Fetch child categories.
#[hayashi_fn]
pub fn fred_category_children(category_id: String) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("category_id", category_id.as_str())];
    let json = fred_request("/category/children", &api_key, &params)?;
    let categories = json["categories"].as_array().ok_or("missing categories")?;

    Ok(categories_to_df(categories))
}

/// Fetch related categories.
#[hayashi_fn]
pub fn fred_category_related(category_id: String) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("category_id", category_id.as_str())];
    let json = fred_request("/category/related", &api_key, &params)?;
    let categories = json["categories"].as_array().ok_or("missing categories")?;

    Ok(categories_to_df(categories))
}

/// Fetch series within a category.
/// Options: start, end, limit.
#[hayashi_fn]
pub fn fred_category_series(
    category_id: String,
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
        ("category_id", category_id.as_str()),
        ("limit", limit.as_str()),
    ];
    if let Some(ref s) = start {
        params.push(("observation_start", s.as_str()));
    }
    if let Some(ref e) = end {
        params.push(("observation_end", e.as_str()));
    }
    let json = fred_request("/category/series", &api_key, &params)?;
    let series = json["seriess"].as_array().ok_or("missing seriess")?;

    Ok(series_list_to_df(series))
}

/// Fetch tags within a category.
#[hayashi_fn]
pub fn fred_category_tags(category_id: String) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let params = vec![("category_id", category_id.as_str())];
    let json = fred_request("/category/tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

/// Fetch related tags within a category.
#[hayashi_fn]
pub fn fred_category_related_tags(
    category_id: String,
    tag_names: String,
    options: HashMap<String, HayashiValue>,
) -> Result<ArrayRef, String> {
    let api_key = resolve_api_key("")?;
    let limit = opt_i64(&options, "limit")
        .unwrap_or(10)
        .min(1000)
        .to_string();
    let params = vec![
        ("category_id", category_id.as_str()),
        ("tag_names", tag_names.as_str()),
        ("limit", limit.as_str()),
    ];
    let json = fred_request("/category/related_tags", &api_key, &params)?;
    let tags = json["tags"].as_array().ok_or("missing tags")?;

    Ok(tags_to_df(tags))
}

fn categories_to_df(categories: &[Value]) -> ArrayRef {
    let columns = vec![
        ("id", categories.iter().map(|c| json_str(c, "id")).collect()),
        (
            "name",
            categories.iter().map(|c| json_str(c, "name")).collect(),
        ),
        (
            "parent_id",
            categories
                .iter()
                .map(|c| json_str(c, "parent_id"))
                .collect(),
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
