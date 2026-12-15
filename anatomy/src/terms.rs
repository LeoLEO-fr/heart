//! English, Latin, Russian and Greek terms shared by the app and atlas exports.
pub struct VesselTerm {
    pub latin: &'static str,
    pub russian: &'static str,
    pub greek: &'static str,
}

pub fn vessel(key: &str) -> Option<&'static VesselTerm> {
    use std::{collections::HashMap, sync::LazyLock};
    static TERMS: LazyLock<HashMap<&str, VesselTerm>> = LazyLock::new(|| {
        include_str!("vessels.tsv")
            .lines()
            .map(|line| {
                let mut fields = line.split('\t');
                let name = fields.next().unwrap();
                let latin = fields.next().unwrap();
                let russian = fields.next().unwrap();
                let greek = fields.next().unwrap();
                assert!(fields.next().is_none());
                (
                    name,
                    VesselTerm {
                        latin,
                        russian,
                        greek,
                    },
                )
            })
            .collect()
    });
    TERMS.get(key)
}
