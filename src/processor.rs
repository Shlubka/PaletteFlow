use std::error::Error;
use std::{collections::HashMap, fs};

use crate::config::Config;

/// Processor for applying color scheme values to template files
pub struct TemplateProcessor {
    pub config: Config, // Configuration containing template definitions
    pub color_scheme: HashMap<String, Option<String>>, // Color values keyed by variable name
}

impl TemplateProcessor {
    /// Replaces all {{var}} placeholders with values from color_scheme
    ///
    /// # Arguments
    /// * `input` - The template string to process
    /// * `start_var` - Start delimiter for placeholders (e.g., "{{")
    /// * `end_var` - End delimiter for placeholders (e.g., "}}")
    ///
    /// # Returns
    /// String with placeholders replaced by their corresponding values
    fn apply_color_scheme(&self, input: &str, start_var: &str, end_var: &str) -> String {
        let mut result = String::with_capacity(input.len()); // Pre-allocate for efficiency
        let mut rest = input; // Remaining portion of input to process

        loop {
            // Find the next occurrence of the start delimiter
            let Some(start_pos) = rest.find(start_var) else {
                // No more placeholders, append remainder and exit
                result.push_str(rest);
                break;
            };

            // Split at the start delimiter
            let (before, after_start) = rest.split_at(start_pos);
            result.push_str(before); // Append text before placeholder

            // Skip past the start delimiter
            let after_start = &after_start[start_var.len()..];

            // Find the matching end delimiter
            let Some(end_pos) = after_start.find(end_var) else {
                // No closing delimiter found, treat as literal text
                result.push_str(start_var);
                result.push_str(after_start);
                break;
            };

            // Extract the variable name between delimiters
            let (inside, after_end) = after_start.split_at(end_pos);
            let key = inside.trim(); // Remove whitespace around variable name

            // Look up the variable in the color scheme
            match self.color_scheme.get(key) {
                Some(Some(replacement)) => {
                    // Variable found, replace with its value
                    result.push_str(replacement);
                }
                _ => {
                    // Variable not found or value is None, leave placeholder unchanged
                    result.push_str(start_var);
                    result.push_str(inside);
                    result.push_str(end_var);
                }
            }

            // Continue processing after the end delimiter
            rest = &after_end[end_var.len()..];
        }

        result
    }

    /// Processes all templates defined in the configuration
    ///
    /// # Returns
    /// Result indicating success or failure
    ///
    /// # Errors
    /// Returns errors for file I/O operations and template processing failures
    pub fn process(&self) -> Result<(), Box<dyn Error>> {
        let global_start = self.config.global_start_template_var.clone();
        let global_end = self.config.global_end_template_var.clone();

        // Process each template defined in the configuration
        for template in self.config.template.values() {
            // Use template-specific delimiters or fall back to global ones
            let start_var = template
                .local_start_template_var
                .as_deref()
                .unwrap_or(&global_start);

            let end_var = template
                .local_end_template_var
                .as_deref()
                .unwrap_or(&global_end);

            // Read the template file
            let template_content = fs::read_to_string(&template.template_path)?;

            // Apply color scheme replacements
            let processed = self.apply_color_scheme(&template_content, start_var, end_var);

            // Write the processed content to the output file
            fs::write(&template.config_path, processed)?;

            // Execute optional before/after commands if defined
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
