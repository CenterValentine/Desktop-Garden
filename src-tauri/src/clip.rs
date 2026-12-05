use serde::Serialize;

/// One captured piece of text — the unit everything else works with.
/// It is saved to history, shown in the picker, and (later) sent to destinations
/// such as Digital Garden.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: i64,
    pub text: String,
    /// Name of the app that was in front when the copy was noticed, if known.
    pub source_app: Option<String>,
    /// Unix time in milliseconds.
    pub created_at: i64,
}
