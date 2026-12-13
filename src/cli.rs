use agon_osd::{Action, Feature};
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "agon-ctl",
    version,
    about = "Native OSD control for AGON displays",
    arg_required_else_help = true,
    after_help = "Values accept decimal, 0x-prefixed hexadecimal, or names listed by 'features'. One-shot actions are listed by 'actions'."
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    #[command(about = "List supported AOC external displays")]
    List,
    #[command(about = "List known OSD features and accepted named values")]
    Features,
    #[command(about = "List known one-shot OSD actions")]
    Actions,
    #[command(
        about = "Read current/max values, device-advertised capability lists, and action support"
    )]
    Capabilities {
        #[arg(short, long, value_name = "ID|NAME")]
        display: Option<String>,
    },
    #[command(about = "Read an OSD feature")]
    Get {
        #[arg(value_parser = parse_feature)]
        feature: Feature,
        #[arg(short, long, value_name = "ID|NAME")]
        display: Option<String>,
    },
    #[command(about = "Set an OSD feature and read back the result")]
    Set {
        #[arg(value_parser = parse_feature)]
        feature: Feature,
        value: String,
        #[arg(short, long, value_name = "ID|NAME")]
        display: Option<String>,
    },
    #[command(about = "Trigger a one-shot OSD action without readback")]
    Trigger {
        #[arg(value_parser = parse_action)]
        action: Action,
        #[arg(short, long, value_name = "ID|NAME")]
        display: Option<String>,
    },
}

fn parse_feature(input: &str) -> Result<Feature, String> {
    Feature::from_name(input).ok_or_else(|| {
        format!("unknown feature '{input}'; run 'agon-ctl features' for the supported names")
    })
}

fn parse_action(input: &str) -> Result<Action, String> {
    Action::from_name(input).ok_or_else(|| {
        format!("unknown action '{input}'; run 'agon-ctl actions' for the supported names")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_actions_and_trigger_commands() {
        let cli = Cli::try_parse_from(["agon-ctl", "actions"]).unwrap();
        assert!(matches!(cli.command, Command::Actions));

        let cli = Cli::try_parse_from([
            "agon-ctl",
            "trigger",
            "PIXEL_REFRESH",
            "--display",
            "AG326UZD2",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Command::Trigger {
                action: Action::PixelRefresh,
                display: Some(ref display),
            } if display == "AG326UZD2"
        ));

        assert!(Cli::try_parse_from(["agon-ctl", "trigger", "brightness"]).is_err());
    }
}
