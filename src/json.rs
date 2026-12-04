#[allow(unused)]
/// Turns a json-formatted &str into a pretty-printed json String.
pub fn format_json(json: &str) -> String {
    let temp: serde_json::Value = serde_json::from_str(json).expect("????");
    return serde_json::to_string_pretty(&temp).expect("????");
}