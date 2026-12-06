use serde::Serialize;

#[laravel::query]
#[derive(Serialize)]
pub struct Search {
    #[validate(max_length(100))]
    pub search: Option<String>,
}
