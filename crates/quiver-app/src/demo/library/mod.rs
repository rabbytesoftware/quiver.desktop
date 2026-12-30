mod row;
mod rows;

use quiver_state::domain::{AcceptedType, ArrowState};
use quiver_state::persistence::ArrowCatalogRecord;

use super::{extensions, pictures};
use row::Row;

const DEMO_ARROWS: &str = "QUIVER_DEMO_ARROWS";

pub struct DemoLibrary {
    pub records: Vec<ArrowCatalogRecord>,
    pub states: Vec<ArrowState>,
}

fn record_of(row: &Row) -> ArrowCatalogRecord {
    ArrowCatalogRecord {
        connection_id: "local".into(),
        namespace: format!("github.com/rabbyte/{}", row.slug),
        name: row.name.into(),
        description: row.description.into(),
        tags: row.tags.iter().map(|tag| (*tag).into()).collect(),
        icon: match row.banner {
            true => pictures::worn_icon(row.slug),
            false => pictures::own_icon(row.slug),
        },
        banner: match row.banner {
            true => Some(pictures::worn_banner(row.slug)),
            false => pictures::own_banner(row.slug),
        },
        version: row.version.into(),
        last_used_at: row.used.map(Into::into),
        accepts: accepts(row.slug),
        ..ArrowCatalogRecord::default()
    }
}

fn accepts(slug: &str) -> Vec<AcceptedType> {
    match extensions::APP.ends_with(slug) {
        true => extensions::accepts(),
        false => Vec::new(),
    }
}

fn generated_record(number: usize) -> ArrowCatalogRecord {
    ArrowCatalogRecord {
        connection_id: "local".into(),
        namespace: format!("github.com/generated/arrow-{number:05}"),
        name: format!("Generated Arrow {number:05}"),
        description: format!("Generated library entry number {number} for list measurements."),
        version: "v1.0.0".into(),
        ..ArrowCatalogRecord::default()
    }
}

pub fn generated_count() -> usize {
    std::env::var(DEMO_ARROWS)
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(0)
}

impl DemoLibrary {
    pub fn empty() -> Self {
        Self {
            records: Vec::new(),
            states: Vec::new(),
        }
    }

    pub fn of_the_boards() -> Self {
        let rows = rows::rows();
        Self {
            records: rows.iter().map(record_of).collect(),
            states: rows.iter().map(|row| row.state).collect(),
        }
    }

    pub fn of_extensions() -> Self {
        let records = extensions::installed();
        Self {
            states: vec![ArrowState::Ready; records.len()],
            records,
        }
    }

    pub fn generated(count: usize) -> Self {
        Self::at_rest((0..count).map(generated_record).collect())
    }

    pub fn at_rest(records: Vec<ArrowCatalogRecord>) -> Self {
        Self {
            states: vec![ArrowState::Ready; records.len()],
            records,
        }
    }

    pub fn without_spinners(mut self) -> Self {
        self.states.fill(ArrowState::Ready);
        self
    }

    pub fn and(
        mut self,
        more: Self,
    ) -> Self {
        self.records.extend(more.records);
        self.states.extend(more.states);
        self
    }
}
