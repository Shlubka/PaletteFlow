use std::error::Error;
use std::{collections::HashMap, fs};

use crate::config::Config;

pub struct TemplateProcessor {
    pub config: Config,
    pub color_scheme: HashMap<String, Option<String>>,
}

impl TemplateProcessor {
    /// Заменяет все {{var}} на значения из color_scheme
    fn apply_color_scheme(&self, input: &str, start_var: &str, end_var: &str) -> String {
        let mut result = String::with_capacity(input.len());
        let mut rest = input;

        loop {
            let Some(start_pos) = rest.find(start_var) else {
                result.push_str(rest);
                break;
            };

            let (before, after_start) = rest.split_at(start_pos);
            result.push_str(before);

            let after_start = &after_start[start_var.len()..];

            let Some(end_pos) = after_start.find(end_var) else {
                result.push_str(start_var);
                result.push_str(after_start);
                break;
            };

            let (inside, after_end) = after_start.split_at(end_pos);
            let key = inside.trim(); // убираем пробелы вокруг

            match self.color_scheme.get(key) {
                Some(Some(replacement)) => {
                    result.push_str(replacement);
                }
                _ => {
                    result.push_str(start_var);
                    result.push_str(inside);
                    result.push_str(end_var);
                }
            }

            rest = &after_end[end_var.len()..];
        }

        result
    }

    pub fn process(&self) -> Result<(), Box<dyn Error>> {
        for (name, template) in &self.config.template {
            let start_var = template.local_start_template_var.as_deref().unwrap_or("{{");

            let end_var = template.local_end_template_var.as_deref().unwrap_or("}}");

            println!("=== {} ===", name);
            println!("  Template: {:?}", template.template_path);

            let template_content = fs::read_to_string(&template.template_path)?;

            let processed = self.apply_color_scheme(&template_content, start_var, end_var);

            fs::write(&template.config_path, processed)?;

            if let Some((cmd, args)) = template.get_command_after() {
                println!("  After: {} {:?}", cmd, args);
            }
            if let Some((cmd, args)) = template.get_command_before() {
                println!("  Before: {} {:?}", cmd, args);
            }
        }
        Ok(())
    }
}
