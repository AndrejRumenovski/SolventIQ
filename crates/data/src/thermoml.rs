//! Common numeric projection of a single ThermoML article in either NIST serialization.
//! Keep block-local variable/property numbers. Resolving property definitions,
//! uncertainty and phase requires retaining the original article.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::io::BufRead;

#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Article {
    #[serde(rename = "Citation")]
    pub citation: Citation,
    #[serde(rename = "Compound", default)]
    pub compounds: Vec<Compound>,
    #[serde(rename = "PureOrMixtureData", default)]
    pub blocks: Vec<Block>,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Citation {
    #[serde(rename = "sDOI")]
    pub doi: Option<String>,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Compound {
    #[serde(rename = "sStandardInChIKey")]
    pub key: Option<String>,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Block {
    #[serde(rename = "nPureOrMixtureDataNumber")]
    pub number: u64,
    #[serde(rename = "NumValues", default)]
    pub rows: Vec<Row>,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Row {
    #[serde(rename = "VariableValue", default)]
    pub conditions: Vec<Variable>,
    #[serde(rename = "PropertyValue")]
    pub values: Vec<Property>,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Variable {
    #[serde(rename = "nVarNumber")]
    pub number: u64,
    #[serde(rename = "nVarValue")]
    pub value: f64,
}
#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub struct Property {
    #[serde(rename = "nPropNumber")]
    pub number: u64,
    #[serde(rename = "nPropValue")]
    pub value: f64,
}
impl Article {
    pub fn read(reader: impl BufRead, xml: bool) -> Result<Self> {
        let article: Self = if xml {
            quick_xml::de::from_reader(reader)?
        } else {
            serde_json::from_reader(reader)?
        };
        for row in article.blocks.iter().flat_map(|b| &b.rows) {
            ensure!(
                !row.values.is_empty()
                    && row.values.iter().all(|p| p.value.is_finite())
                    && row.conditions.iter().all(|p| p.value.is_finite()),
                "missing or non-finite number"
            );
        }
        Ok(article)
    }
}
