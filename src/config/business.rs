use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Business {
    #[env("BUSINESS_TIMEZONE", default = "America/Sao_Paulo")]
    pub timezone: String,
}
