use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Render {
    #[env("RENDER", default = false)]
    pub enabled: bool,
}

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}
