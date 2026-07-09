#![allow(clippy::not_unsafe_ptr_arg_deref)]
pub mod categories;
pub mod releases;
pub mod series;
pub mod sources;
pub mod tags;
pub mod utils;

use hayashi_plugin_sdk::hayashi_plugin;

hayashi_plugin!();

#[cfg(test)]
mod tests {
    use super::utils::*;
    use hayashi_plugin_sdk::value::HayashiValue;
    use serde_json::json;

    // Testa apenas funções puras (sem rede).

    // ── frequency_days ───────────────────────────────────────────────────────

    #[test]
    fn test_frequency_days_known() {
        assert_eq!(frequency_days("d"), Some(1));
        assert_eq!(frequency_days("w"), Some(7));
        assert_eq!(frequency_days("bw"), Some(14));
        assert_eq!(frequency_days("m"), Some(30));
        assert_eq!(frequency_days("q"), Some(90));
        assert_eq!(frequency_days("a"), Some(365));
    }

    #[test]
    fn test_frequency_days_case_insensitive() {
        assert_eq!(frequency_days("D"), Some(1));
        assert_eq!(frequency_days("M"), Some(30));
        assert_eq!(frequency_days("A"), Some(365));
    }

    #[test]
    fn test_frequency_days_unknown() {
        assert_eq!(frequency_days("xyz"), None);
        assert_eq!(frequency_days(""), None);
    }

    // ── parse_fred_date ───────────────────────────────────────────────────────

    #[test]
    fn test_parse_fred_date_valid() {
        use chrono::Datelike;
        let d = parse_fred_date("2020-06-15").unwrap();
        assert_eq!(d.year(), 2020);
        assert_eq!(d.month(), 6);
        assert_eq!(d.day(), 15);
    }

    #[test]
    fn test_parse_fred_date_invalid() {
        assert_eq!(parse_fred_date("not-a-date"), None);
        assert_eq!(parse_fred_date("2020-13-01"), None);
    }

    // ── filter_observations ───────────────────────────────────────────────────

    #[test]
    fn test_filter_observations_start() {
        let obs = vec![
            ("2020-01-01".to_string(), Some(1.0)),
            ("2020-06-01".to_string(), Some(2.0)),
            ("2021-01-01".to_string(), Some(3.0)),
        ];
        let result = filter_observations(obs, Some("2020-06-01"), None, None);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, "2020-06-01");
    }

    #[test]
    fn test_filter_observations_end() {
        let obs = vec![
            ("2020-01-01".to_string(), Some(1.0)),
            ("2020-06-01".to_string(), Some(2.0)),
            ("2021-01-01".to_string(), Some(3.0)),
        ];
        let result = filter_observations(obs, None, Some("2020-06-01"), None);
        assert_eq!(result.len(), 2);
        assert_eq!(result.last().unwrap().0, "2020-06-01");
    }

    #[test]
    fn test_filter_observations_range() {
        let obs = vec![
            ("2020-01-01".to_string(), Some(1.0)),
            ("2020-06-01".to_string(), Some(2.0)),
            ("2021-01-01".to_string(), Some(3.0)),
        ];
        let result = filter_observations(obs, Some("2020-06-01"), Some("2020-12-31"), None);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, "2020-06-01");
    }

    #[test]
    fn test_filter_observations_frequency_annual() {
        // 12 observações mensais — com freq "a" (365 dias), deve manter apenas 1
        let obs: Vec<(String, Option<f64>)> = (1..=12)
            .map(|m| (format!("2020-{:02}-01", m), Some(m as f64)))
            .collect();
        let result = filter_observations(obs, None, None, Some("a"));
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, "2020-01-01");
    }

    // ── json_str / json_opt_str / json_i64 / json_value_to_hayashi ─────────

    #[test]
    fn test_json_str_helpers() {
        let v = json!({"series_id": "GDP", "frequency": "Quarterly"});
        assert_eq!(json_str(&v, "series_id"), "GDP");
        assert_eq!(json_str(&v, "missing"), "");
        assert_eq!(json_opt_str(&v, "frequency"), Some("Quarterly".to_string()));
        assert_eq!(json_opt_str(&v, "missing"), None);
    }

    #[test]
    fn test_json_i64() {
        let v = json!({"count": 42, "offset": 0});
        assert_eq!(json_i64(&v, "count"), Some(42));
        assert_eq!(json_i64(&v, "offset"), Some(0));
        assert_eq!(json_i64(&v, "missing"), None);
    }

    #[test]
    fn test_json_value_to_hayashi_types() {
        // Bool é convertido para Str("true"/"false") pela implementação
        assert_eq!(
            json_value_to_hayashi(&json!(true)),
            HayashiValue::Str("true".to_string())
        );
        assert_eq!(
            json_value_to_hayashi(&json!(false)),
            HayashiValue::Str("false".to_string())
        );
        // Null é convertido para Str("")
        assert_eq!(
            json_value_to_hayashi(&json!(null)),
            HayashiValue::Str(String::new())
        );
        // Números
        assert_eq!(json_value_to_hayashi(&json!(42)), HayashiValue::Int(42));
        assert_eq!(
            json_value_to_hayashi(&json!("hi")),
            HayashiValue::Str("hi".to_string())
        );
        match json_value_to_hayashi(&json!(3.14)) {
            HayashiValue::Float(f) => assert!((f - 3.14).abs() < 1e-6),
            _ => panic!("expected Float"),
        }
    }

    #[test]
    fn test_json_object_to_dict() {
        let v = json!({"a": 1, "b": "hello"});
        let d = json_object_to_dict(&v);
        assert_eq!(d.get("a"), Some(&HayashiValue::Int(1)));
        assert_eq!(d.get("b"), Some(&HayashiValue::Str("hello".to_string())));
    }

    // ── opt_str / opt_i64 ─────────────────────────────────────────────────

    #[test]
    fn test_opt_str() {
        use std::collections::HashMap;
        let mut opts = HashMap::new();
        opts.insert("key".to_string(), HayashiValue::Str("val".to_string()));
        assert_eq!(opt_str(&opts, "key"), Some("val".to_string()));
        assert_eq!(opt_str(&opts, "missing"), None);
    }

    #[test]
    fn test_opt_i64() {
        use std::collections::HashMap;
        let mut opts = HashMap::new();
        opts.insert("n".to_string(), HayashiValue::Int(99));
        assert_eq!(opt_i64(&opts, "n"), Some(99));
        assert_eq!(opt_i64(&opts, "missing"), None);
    }
}
