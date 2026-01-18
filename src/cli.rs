use clap::{ColorChoice, Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(
    version,
    about = "PaletteFlow - Material You theme generator for Linux",
    long_about = "Generate Material Design 3 color schemes from images and apply them to your Linux desktop configuration.",
    color = ColorChoice::Always,
    arg_required_else_help = true
)]
pub struct Arguments {
    #[arg(short = 'l', long, global = true, value_parser = clap::value_parser!(f64))]
    /// Set contrast level from -1.0 to 1.0 [default: 0.0]
    pub contrast_lvl: Option<f64>,

    #[arg(short, long, global = true, default_value_t = true)]
    /// Use dark theme (true) or light theme (false) [default: true]
    pub dark: bool,

    #[arg(short, long, value_name = "FILE")]
    /// Custom path to config file [default: ~/.config/themebuilder/config.toml]
    pub config: Option<String>,

    #[arg(short, long, global = true, default_value = "tonalspot")]
    /// Color scheme variant (tonalspot, monochrome, neutral, vibrant, content, fidelity)
    pub variant: String,

    #[command(subcommand)]
    pub command: Command,

    #[arg(short = 'u', long = "update", global = true)]
    /// Update cache for current image
    pub update: bool,

    #[arg(short = 'p', long = "print", global = true)]
    /// Print color scheme only, don't apply to templates
    pub print: bool,
}

#[derive(Debug, Subcommand, Clone)]
pub enum Command {
    /// Generate theme from image file
    Img {
        /// Path to image file
        path: String,
    },

    /// Generate theme from GIF file (uses first frame)
    Gif {
        /// Path to GIF file
        path: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_img_command_parsing() {
        let args = Arguments::try_parse_from(["app", "img", "image.png"]).unwrap();
        assert!(matches!(args.command, Command::Img { path } if path == "image.png"));
        assert!(args.config.is_none());
        assert!(!args.update);
        assert!(!args.print);
        assert!(args.dark);
        assert_eq!(args.variant, "tonalspot");
    }

    #[test]
    fn test_variant_option() {
        let args =
            Arguments::try_parse_from(["app", "--variant", "monochrome", "img", "image.png"])
                .unwrap();
        assert_eq!(args.variant, "monochrome");

        let args = Arguments::try_parse_from(["app", "-v", "vibrant", "img", "image.png"]).unwrap();
        assert_eq!(args.variant, "vibrant");
    }
}
