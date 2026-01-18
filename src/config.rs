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
