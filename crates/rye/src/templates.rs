use tera::{Tera, Context};

#[derive(Clone, Debug)]
pub struct TemplateEngine {
    tera: Tera,
}

impl TemplateEngine {
    /// Create a new TemplateEngine from a templates directory
    pub fn new(templates_dir: &str) -> Result<Self, tera::Error> {
        let pattern = format!("{}/**/*", templates_dir);
        let tera = Tera::new(&pattern)?;
        Ok(Self { tera })
    }

    /// Render a template with the given context
    pub fn render(&self, template_name: &str, context: &Context) -> Result<String, tera::Error> {
        self.tera.render(template_name, context)
    }

    /// Get a reference to the underlying Tera instance for advanced usage
    pub fn tera(&self) -> &Tera {
        &self.tera
    }
}

impl Default for TemplateEngine {
    fn default() -> Self {
        Self::new("templates").unwrap_or_else(|_| {
            // Fallback to empty Tera if templates directory doesn't exist
            Self {
                tera: Tera::default(),
            }
        })
    }
}
