use std::collections::HashSet;

use crate::{alpha::ActivityId, log_projection::TraceProjection};

/// Relation between two activities in the trace.
/// First value represents `from`.
/// Second value represents `to`.
pub type Relation = (ActivityId, ActivityId);

/// Types of activity relations derived from directly-follows relations.
pub enum ActivityRelation {
    /// `from` is directly followed by `to`, but not vice versa.
    Causal(Relation),
    /// Neither `from` is directly followed by `to`, nor `to` by `from`.
    Conflict(Relation),
    /// Both `from` is directly followed by `to`, and `to` is directly followed by `from`.
    Parallel(Relation),
}

/// Activity relation classification (footprint) of an event log.
pub struct Footprint {
    relations: Vec<ActivityRelation>,
}

impl Footprint {
    pub fn new(activities: &[ActivityId], traces: &[TraceProjection]) -> Self {
        let directly_follows: HashSet<Relation> = get_directly_follows_relations(traces);

        let relations = collect_relations(activities, directly_follows);

        Self { relations }
    }

    pub fn causal(&self) -> HashSet<Relation> {
        self.relations
            .iter()
            .filter_map(|r| match r {
                ActivityRelation::Causal(r) => Some(*r),
                _ => None,
            })
            .collect()
    }

    pub fn conflict(&self) -> HashSet<Relation> {
        self.relations
            .iter()
            .filter_map(|r| match r {
                ActivityRelation::Conflict(r) => Some(*r),
                _ => None,
            })
            .collect()
    }

    pub fn parallel(&self) -> HashSet<Relation> {
        self.relations
            .iter()
            .filter_map(|r| match r {
                ActivityRelation::Parallel(r) => Some(*r),
                _ => None,
            })
            .collect()
    }
}

fn collect_relations(
    activities: &[ActivityId],
    directly_follows: HashSet<(ActivityId, ActivityId)>,
) -> Vec<ActivityRelation> {
    let n = activities.len();
    let mut relations = Vec::new();
    for i in 0..n {
        for j in i..n {
            let x = activities[i];
            let y = activities[j];

            let x_follows_y = directly_follows.contains(&(x, y));
            let y_follows_x = directly_follows.contains(&(y, x));

            match (x_follows_y, y_follows_x) {
                (true, false) => {
                    relations.push(ActivityRelation::Causal((x, y)));
                }
                (false, true) => {
                    relations.push(ActivityRelation::Causal((y, x)));
                }
                (true, true) => {
                    relations.push(ActivityRelation::Parallel((x, y)));
                    relations.push(ActivityRelation::Parallel((y, x)));
                }
                (false, false) => {
                    relations.push(ActivityRelation::Conflict((x, y)));
                    relations.push(ActivityRelation::Conflict((y, x)));
                }
            }
        }
    }
    relations
}

fn get_directly_follows_relations(traces: &[TraceProjection]) -> HashSet<Relation> {
    let mut directly_follows: HashSet<Relation> = HashSet::new();
    for trace in traces {
        directly_follows.extend(trace.events.windows(2).map(|events| (events[0], events[1])));
    }
    directly_follows
}
