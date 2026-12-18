//! NVIDIA's two public XML menus. IDs are data, never links or query fragments.
use super::{Failure, Mapping, Target};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lookup {
    Series,
    Products(u16),
}

#[derive(Debug, Deserialize)]
enum Response {
    LookupValueSearch {
        #[serde(rename = "LookupValues")]
        values: Rows,
    },
}

#[derive(Debug, Deserialize)]
struct Rows {
    #[serde(rename = "LookupValue")]
    rows: Vec<LookupValue>,
}

#[derive(Debug, Deserialize)]
pub struct LookupValue {
    #[serde(rename = "@ParentID")]
    parent: u16,
    #[serde(rename = "Value")]
    pub id: u16,
    #[serde(rename = "Name")]
    pub name: String,
}

impl Lookup {
    pub fn parse(self, body: &[u8]) -> Result<Vec<LookupValue>, Failure> {
        use Failure::InvalidResult;
        let xml = std::str::from_utf8(body).map_err(|_| InvalidResult)?.trim();
        if xml.contains("<!DOCTYPE") {
            return Err(InvalidResult);
        }
        let mut reader = quick_xml::de::Deserializer::from_str(xml);
        let Response::LookupValueSearch { values } =
            Response::deserialize(&mut reader).map_err(|_| InvalidResult)?;
        if !reader.is_empty() {
            return Err(InvalidResult);
        }
        let mut rows = values.rows;
        if self == Self::Series {
            // TypeID=2 also contains professional, server and other families.
            rows.retain(|row| row.parent == 1);
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        if rows.is_empty()
            || rows.iter().any(|row| {
                row.id == 0
                    || !ids.insert(row.id)
                    || matches!(self, Self::Products(parent) if parent == 0 || row.parent != parent)
                    || row.name.trim().is_empty()
                    || row.name.len() > 160
                    || !names.insert(super::normalized(&row.name))
            })
        {
            return Err(InvalidResult);
        }
        Ok(rows)
    }
}

impl Target {
    pub fn matches_series(&self, series: &LookupValue) -> bool {
        series.parent == 1 && super::normalized(&series.name) == super::normalized(&self.series)
    }

    /// Both IDs and labels must belong to the matched family. Ambiguous
    /// aliases (e.g. two IDs for the same normalized SKU) are not selectable.
    pub fn resolve<'a>(
        &self,
        series: &'a LookupValue,
        products: &'a [LookupValue],
    ) -> Option<Mapping<'a>> {
        if !self.matches_series(series) {
            return None;
        }
        let mut matching = products
            .iter()
            .filter(|row| row.parent == series.id && self.sku.matches(&row.name));
        let product = matching.next()?;
        matching.next().is_none().then_some(Mapping {
            psid: series.id,
            pfid: product.id,
            series: &series.name,
            product: &product.name,
            os: self.os,
        })
    }
}
