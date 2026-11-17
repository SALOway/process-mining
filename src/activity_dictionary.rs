use std::collections::HashMap;

use crate::alpha::ActivityId;

#[derive(Debug, Default, Clone)]
pub struct ActivityDictionary {
    to_id: HashMap<String, ActivityId>,
    to_name: Vec<String>,
}

impl ActivityDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_activities(activities: &[&str]) -> Self {
        let mut dict = Self::new();
        for &name in activities {
            dict.get_or_create(name);
        }
        dict
    }

    pub fn get_id(&self, name: &str) -> Option<ActivityId> {
        self.to_id.get(name).copied()
    }

    pub fn get_name(&self, id: ActivityId) -> Option<&str> {
        self.to_name.get(id as usize).map(|s| s.as_str())
    }

    pub fn get_or_create(&mut self, name: &str) -> ActivityId {
        if let Some(&id) = self.to_id.get(name) {
            id
        } else {
            let new_id = self.to_name.len() as ActivityId;
            self.to_id.insert(name.to_string(), new_id);
            self.to_name.push(name.to_string());
            new_id
        }
    }
}
