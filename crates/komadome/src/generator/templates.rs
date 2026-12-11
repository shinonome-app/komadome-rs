use anyhow::{Context, Result};
use natsuzora::{Partials, Template};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Pre-compiled template registry. The templates share one `Partials`, so
/// a partial is parsed once, when it is first included, for all of them.
pub struct TemplateRegistry {
    templates: HashMap<String, Template>,
}

impl TemplateRegistry {
    /// Load and compile all templates from a directory
    pub fn load(template_dir: &Path) -> Result<Self> {
        let partials = Partials::new(template_dir)
            .with_context(|| format!("Invalid template directory: {}", template_dir.display()))?;
        let mut templates = HashMap::new();

        // Find all .ntzr template files
        let entries = super::find_files_with_ext(template_dir, "ntzr")?;

        for entry in entries {
            let rel_path = entry
                .strip_prefix(template_dir)
                .unwrap_or(&entry)
                .to_string_lossy()
                .replace('\\', "/");

            let name = rel_path.trim_end_matches(".ntzr").to_string();
            let source = fs::read_to_string(&entry)
                .with_context(|| format!("Failed to read template: {}", entry.display()))?;

            let tmpl = Template::parse(&source)
                .with_context(|| format!("Failed to parse template: {name}"))?
                .with_partials(&partials);

            templates.insert(name, tmpl);
        }

        Ok(Self { templates })
    }

    /// Get a compiled template by name
    pub fn get(&self, name: &str) -> Option<&Template> {
        self.templates.get(name)
    }

    /// Render a template with data
    pub fn render(&self, name: &str, data: &serde_json::Value) -> Result<String> {
        let tmpl = self
            .get(name)
            .with_context(|| format!("Template not found: {name}"))?;

        tmpl.render(data)
            .map_err(|e| anyhow::anyhow!("Render error in {name}: {e}"))
    }

    /// List all loaded template names
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.templates.keys()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_template_registry() {
        let dir = TempDir::new().unwrap();

        // Create a simple template
        let tmpl_path = dir.path().join("test.ntzr");
        let mut file = fs::File::create(&tmpl_path).unwrap();
        writeln!(file, "Hello, {{[ name ]}}!").unwrap();

        let registry = TemplateRegistry::load(dir.path()).unwrap();
        assert!(registry.get("test").is_some());

        let result = registry
            .render("test", &serde_json::json!({"name": "World"}))
            .unwrap();
        assert_eq!(result, "Hello, World!\n");
    }
}
