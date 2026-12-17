// @generated automatically by Diesel CLI.

diesel::table! {
    issues (id) {
        id -> Int4,
        num -> Int4,
        title -> Text,
        body -> Text,
        is_open -> Bool,
    }
}
