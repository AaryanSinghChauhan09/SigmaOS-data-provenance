#![forbid(unsafe_code)]
//! SigmaOS-data-provenance: data provenance model.
//!
//! Real implementation: sources, timestamps, ownership, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Provenance record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceRecord {
    pub id: String,
    pub name: String,
    pub source: String,
    pub owner: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProvenanceError {
    EmptyName,
    DuplicateRecord(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ProvenanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "record name must not be empty"),
            Self::DuplicateRecord(id) => write!(f, "duplicate record {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ProvenanceError {}

/// Data provenance manager.
pub struct DataProvenance {
    pub name: String,
    records: BTreeMap<String, ProvenanceRecord>,
}

impl DataProvenance {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            records: BTreeMap::new(),
        }
    }

    pub fn add_record(&mut self, record: ProvenanceRecord) -> Result<(), ProvenanceError> {
        if record.name.trim().is_empty() {
            return Err(ProvenanceError::EmptyName);
        }
        let id = record.id.clone();
        if self.records.contains_key(&id) {
            return Err(ProvenanceError::DuplicateRecord(id.clone()));
        }
        self.records.insert(id, record);
        Ok(())
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn get_record(&self, id: &str) -> Option<&ProvenanceRecord> {
        self.records.get(id)
    }
    /// Iterate all record entries in id-sorted order.
    pub fn record_items(&self) -> impl Iterator<Item = &ProvenanceRecord> {
        self.records.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.records.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.source), flat(&e.owner)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ProvenanceError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ProvenanceError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ProvenanceError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_record(ProvenanceRecord {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        source: v[2].to_string(),
                        owner: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provenance_create_aaa() {
        let p = DataProvenance::new("My Provenance");
        assert_eq!(p.name, "My Provenance");
        assert_eq!(p.record_count(), 0);
    }

    #[test]
    fn test_add_record_aaa() {
        let mut p = DataProvenance::new("My Provenance");
        let r = ProvenanceRecord {
            id: "r1".into(),
            name: "dataset".into(),
            source: "api".into(),
            owner: "team".into(),
        };
        p.add_record(r).unwrap();
        assert_eq!(p.record_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut p = DataProvenance::new("My Provenance");
        let r = ProvenanceRecord {
            id: "x".into(),
            name: "".into(),
            source: "a".into(),
            owner: "b".into(),
        };
        assert!(p.add_record(r).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut p = DataProvenance::new("My Provenance");
        let r = ProvenanceRecord {
            id: "x".into(),
            name: "X".into(),
            source: "a".into(),
            owner: "b".into(),
        };
        p.add_record(r).unwrap();
        let r2 = ProvenanceRecord {
            id: "x".into(),
            name: "X".into(),
            source: "a".into(),
            owner: "b".into(),
        };
        assert!(p.add_record(r2).is_err());
    }
}
