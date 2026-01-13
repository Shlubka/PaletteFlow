use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_start_var")]
    pub global_start_template_var: String,

    #[serde(default = "default_end_var")]
    pub global_end_template_var: String,

    pub template: HashMap<String, TemplateConfig>,
}

fn default_start_var() -> String {
    "{{".to_string()
}

fn default_end_var() -> String {
    "}}".to_string()
}

impl Config {
    pub fn print_config(&self) {
        println!(
            "Глобальный синтаксис переменных: {}name{}",
            &self.global_start_template_var, &self.global_end_template_var
        );
        for (name, template) in &self.template {
            println!("=== {} ===", name);
            println!("  Template: {:?}", template.template_path);
            println!("  Config: {:?}", template.config_path);

            if let Some((cmd, args)) = template.get_command_after() {
                println!("  After: {} {:?}", cmd, args);
            }
            if let Some((cmd, args)) = template.get_command_before() {
                println!("  Before: {} {:?}", cmd, args);
            }
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct TemplateConfig {
    //#[serde(default = "default_start_var")]
    pub local_start_template_var: Option<String>,

    //#[serde(default = "default_end_var")]
    pub local_end_template_var: Option<String>,

    pub template_path: PathBuf,
    pub config_path: PathBuf,

    #[serde(default)]
    pub command_before: Vec<String>,

    #[serde(default)]
    pub command_after: Vec<String>,
}

impl TemplateConfig {
    pub fn get_command_before(&self) -> Option<(&str, &[String])> {
        self.command_before
            .split_first()
            .map(|(cmd, args)| (cmd.as_str(), args))
    }

    pub fn get_command_after(&self) -> Option<(&str, &[String])> {
        self.command_after
            .split_first()
            .map(|(cmd, args)| (cmd.as_str(), args))
    }
}
