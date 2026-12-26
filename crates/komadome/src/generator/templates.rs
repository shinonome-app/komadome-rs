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

    /// `{[!unsecure x ]}` outputs its value as HTML: Natsuzora neither escapes it nor
    /// checks where it is written. It is for the columns that people who edit the
    /// database write as HTML on purpose, and nothing else. This is the whole list; a
    /// template that gains an `unsecure` (a `{[ title ]}` turned into one by mistake,
    /// say) fails here, where the snapshots would pass, their fixtures having no markup
    /// in such values.
    #[test]
    fn unsecure_is_only_where_the_value_is_html() {
        // (template, value): where the HTML comes from
        let expected: &[(&str, &str)] = &[
            // works.description, with newlines turned into <br>
            // original_books.note: the public note of a book, written by an administrator. The
            // published site writes it as HTML, and some notes have <br> or a link.
            ("cards/show", "book.note"),
            ("cards/show", "description"),
            // works.first_appearance
            ("cards/show", "first_appearance"),
            // works.note, without the link.js tags of the old site
            ("cards/show", "note"),
            // sites.note: the public note of a related site, as original_books.note
            ("cards/show", "site.note"),
            // people.description, with newlines turned into <br>
            ("cards/show", "wp.description"),
            // people.description
            ("people/show", "description"),
            // sites.note
            ("people/show", "site.note"),
            // news_entries.body, with newlines turned into <br>
            ("soramoyou/index", "entry.body_html"),
            ("soramoyou/year", "entry.body_html"),
            // editable_contents.value, a Natsuzora fragment rendered by top::render_editable_content
            ("top/index", "editable_content_html"),
        ];

        let dir = crate::test_support::manifest("../../templates");
        let tag = regex::Regex::new(r"\{\[-?\s*!\s*unsecure\s+([A-Za-z0-9_.]+)").unwrap();
        let mut found: Vec<(String, String)> = Vec::new();
        for path in crate::generator::find_files_with_ext(&dir, "ntzr").unwrap() {
            let name = path
                .strip_prefix(&dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
                .trim_end_matches(".ntzr")
                .to_string();
            let source = fs::read_to_string(&path).unwrap();
            for m in tag.captures_iter(&source) {
                found.push((name.clone(), m[1].to_string()));
            }
        }
        found.sort();

        let expected: Vec<(String, String)> = expected
            .iter()
            .map(|(t, v)| (t.to_string(), v.to_string()))
            .collect();
        assert_eq!(
            found, expected,
            "the places where a template outputs HTML unescaped changed; \
             list a new one here only if its value is HTML written on purpose"
        );
    }
}
