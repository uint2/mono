// @generated automatically by Diesel CLI.

diesel::table! {
    issues (id) {
        id -> Integer,
        num -> Integer,
        title -> Text,
        body -> Text,
        is_open -> Bool,
    }
}
