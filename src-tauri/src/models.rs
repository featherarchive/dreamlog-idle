use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Entry {
    pub id: i64,
    pub date: String,
    pub dream_text: String,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EntryFull {
    pub id: i64,
    pub date: String,
    pub dream_text: String,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
    pub mood_values: Vec<MoodValue>,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MoodDimension {
    pub id: i64,
    pub name: String,
    pub emoji: String,
    pub color: String,
    pub min_label: String,
    pub max_label: String,
    pub order_index: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MoodDimensionInput {
    pub id: Option<i64>,
    pub name: String,
    pub emoji: String,
    pub color: String,
    pub min_label: String,
    pub max_label: String,
    pub order_index: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MoodValue {
    pub dimension_id: i64,
    pub value: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TagInput {
    pub id: Option<i64>,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MoodPoint {
    pub date: String,
    pub value: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DimHistory {
    pub dimension: MoodDimension,
    pub points: Vec<MoodPoint>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TagFrequency {
    pub tag: Tag,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CalendarDay {
    pub date: String,
    pub avg_mood: Option<f64>,
    pub has_dream: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Stats {
    pub total_entries: i64,
    pub streak: i64,
    pub total_words: i64,
    pub avg_mood: Option<f64>,
}
