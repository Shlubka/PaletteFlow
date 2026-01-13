use clap::{ColorChoice, Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None, color = ColorChoice::Always)]
pub struct Arguments {
    /// Пенис гойда, гойда пенис
    #[arg(short = 'l', long, global = true)]
    pub contrast_lvl: Option<f64>,

    #[arg(short, long)]
    pub config: Option<String>,

    #[command(subcommand)]
    pub command: Command,

    #[arg(short = 'u', long = "update", global = true)]
    pub update: bool,

    #[arg(short = 'p', long = "print", global = true)]
    pub print: bool,
}

#[derive(Debug, Subcommand, Clone)]
pub enum Command {
    Img { path: String },
    Gif { path: String },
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
    }

    #[test]
    fn test_gif_command_parsing() {
        let args = Arguments::try_parse_from(["app", "gif", "animation.gif"]).unwrap();
        assert!(matches!(args.command, Command::Gif { path } if path == "animation.gif"));
    }
}
