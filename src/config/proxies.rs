use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// Comma-separated addresses or networks of the reverse proxies in front of the app, such as
    /// the Docker network of a reverse proxy such as Traefik. Left empty, Laravel's default applies,
    /// which already trusts the proxy on Laravel Cloud.
    #[env("TRUSTED_PROXIES", default = "")]
    pub trusted: String,
}

impl Proxies {
    pub fn list(&self) -> Vec<&str> {
        self.trusted
            .split(',')
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .collect()
    }
}
