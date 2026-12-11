use anyhow::{Context, Result};
use natsuzora::{Partials, Template};
use std::fs;

use crate::config::Config;
use crate::generator::contracts::ContractRegistry;

pub fn run(config: &Config) -> Result<()> {
    let templates_dir = &config.templates.directory;
    let contracts_dir = templates_dir
        .parent()
        .expect("templates directory must have a parent")
        .join("contracts");

    if !contracts_dir.exists() {
        println!("Contracts directory not found: {}", contracts_dir.display());
        return Ok(());
    }

    if !templates_dir.exists() {
        println!("Templates directory not found: {}", templates_dir.display());
        return Ok(());
    }

    println!("Loading contracts from {}...", contracts_dir.display());
    let registry = ContractRegistry::load(&contracts_dir)?;
    let mut contract_names: Vec<String> = registry.names().cloned().collect();
    contract_names.sort();

    println!("Found {} contract(s).\n", contract_names.len());

    let mut total_errors = 0usize;
    let mut checked = 0usize;
    let mut skipped = 0usize;

    // partial (include 先) はテンプレート横断で共有されるので、ループ外で 1 個だけ
    // 生成して、パースしたパーシャルを契約間で使い回す。
    let mut loader = Partials::new(templates_dir)
        .with_context(|| format!("Invalid templates directory: {}", templates_dir.display()))?;

    for name in &contract_names {
        let template_path = templates_dir.join(format!("{name}.ntzr"));

        if !template_path.exists() {
            println!("  skip: {name}.ntzc (no matching template)");
            skipped += 1;
            continue;
        }

        let contract = registry
            .get(name)
            .expect("the name comes from the registry");
        let template_source = fs::read_to_string(&template_path)
            .with_context(|| format!("reading template {}", template_path.display()))?;

        let parsed = match Template::parse(&template_source) {
            Ok(t) => t,
            Err(e) => {
                println!("  PARSE ERROR: {name}.ntzr: {e}");
                total_errors += 1;
                continue;
            }
        };

        let errors = natsuzora_contract::check_template(parsed.ast(), contract, &mut loader);

        checked += 1;

        if errors.is_empty() {
            println!("  ok: {name}");
        } else {
            for error in &errors {
                println!(
                    "  {}:{}:{}: error: {}",
                    template_path.display(),
                    error.location.line,
                    error.location.column,
                    error.message
                );
                if let Some(suggestion) = &error.suggestion {
                    println!("    hint: {suggestion}");
                }
            }
            total_errors += errors.len();
        }
    }

    println!();
    println!(
        "Checked {checked} template(s), skipped {skipped}, found {total_errors} violation(s)."
    );

    if total_errors > 0 {
        anyhow::bail!("{total_errors} violation(s) found");
    }

    Ok(())
}
