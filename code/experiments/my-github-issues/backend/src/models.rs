use diesel::prelude::*;

use crate::schema;

#[derive(Debug, HasQuery, Insertable)]
#[diesel(table_name = schema::issues)]
pub struct Issue {
    pub id: i32,
    pub num: i32,
    pub title: String,
    pub body: String,
    pub is_open: bool,
}

impl Issue {
    pub fn new(id: i32, num: i32, title: &str, body: &str) -> Self {
        Self { id, num, title: title.to_string(), body: body.to_string(), is_open: true }
    }
}
