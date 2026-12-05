use std::collections::BTreeMap;

use ordered_float::NotNan;
use serde::{Deserialize, Serialize};


#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct OsmResponse {
    pub version: String,
    pub generator: String,
    pub copyright: String,
    pub attribution: String,
    pub license: String,
    pub elements: Vec<Element>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ElementType {
    Node,
    Way,
    Relation,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Element {
    Node(Node),
    Way(Way),
    Relation(Relation),
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ElementProperties {
    pub id: i64,
    pub timestamp: String,
    pub version: i64,
    pub changeset: i64,
    pub user: String,
    pub uid: i64,
    #[serde(default)] pub tags: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Node {
    #[serde(flatten)]
    pub properties: ElementProperties,

    pub lat: NotNan<f64>,
    pub lon: NotNan<f64>,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Way {
    #[serde(flatten)]
    pub properties: ElementProperties,

    pub nodes: Vec<i64>,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Relation {
    #[serde(flatten)]
    pub properties: ElementProperties,

    pub members: Vec<RelationMember>,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct RelationMember {
    #[serde(rename = "type")]
    pub member_type: ElementType,

    #[serde(rename = "ref")]
    pub member_id: i64,

    pub role: String,
}
