use std::str::FromStr;

const COMMAND_PREFIX: char = '!';

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Command {
    name: String,
    args: Vec<String>,
}

impl Command {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct NotACommand;

impl FromStr for Command {
    type Err = NotACommand;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let rest = text.strip_prefix(COMMAND_PREFIX).ok_or(NotACommand)?;
        let (name, args) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));

        if name.is_empty() {
            return Err(NotACommand);
        }

        Ok(Self {
            name: name.to_owned(),
            args: args.split_whitespace().map(str::to_owned).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(name: &str, args: &[&str]) -> Command {
        Command {
            name: name.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        }
    }

    #[test]
    fn parses_command_name_and_args() {
        assert_eq!("!music".parse(), Ok(command("music", &[])));
        assert_eq!(
            "!skip please now".parse(),
            Ok(command("skip", &["please", "now"]))
        );
    }

    #[test]
    fn splits_args_on_whitespace() {
        assert_eq!(
            "!say  hello\tworld\n".parse(),
            Ok(command("say", &["hello", "world"]))
        );
    }

    #[test]
    fn keeps_any_command_name() {
        assert_eq!("!discord".parse(), Ok(command("discord", &[])));
    }

    #[test]
    fn requires_name_right_after_prefix() {
        assert_eq!("! music".parse::<Command>(), Err(NotACommand));
        assert_eq!("!".parse::<Command>(), Err(NotACommand));
        assert_eq!("hello !music".parse::<Command>(), Err(NotACommand));
    }
}
