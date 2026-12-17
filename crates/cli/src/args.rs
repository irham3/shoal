//! A small `--key value` parser, so the CLI needs no extra dependency.

use std::collections::BTreeMap;

/// Options that take no value.
const FLAGS: &[&str] = &["verbose"];

pub struct Args {
    pub command: Vec<String>,
    options: BTreeMap<String, String>,
}

impl Args {
    /// Leading words are the command; the rest must be `--key value` pairs
    /// or one of the `FLAGS`.
    pub fn parse(raw: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let mut command = Vec::new();
        let mut options = BTreeMap::new();
        let mut iter = raw.into_iter();
        while let Some(word) = iter.next() {
            match word.strip_prefix("--") {
                Some(key) => {
                    let value = if FLAGS.contains(&key) {
                        String::new()
                    } else {
                        iter.next()
                            .ok_or_else(|| format!("--{key} needs a value"))?
                    };
                    if options.insert(key.to_string(), value).is_some() {
                        return Err(format!("--{key} given twice"));
                    }
                }
                None if options.is_empty() => command.push(word),
                None => return Err(format!("unexpected argument '{word}'")),
            }
        }
        Ok(Args { command, options })
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.options.get(key).map(String::as_str)
    }

    pub fn flag(&self, key: &str) -> bool {
        self.options.contains_key(key)
    }

    pub fn require(&self, key: &str) -> Result<&str, String> {
        self.get(key).ok_or_else(|| format!("missing --{key}"))
    }

    pub fn number<T: std::str::FromStr>(&self, key: &str, default: T) -> Result<T, String> {
        match self.get(key) {
            None => Ok(default),
            Some(raw) => raw
                .parse()
                .map_err(|_| format!("--{key} must be a number, got '{raw}'")),
        }
    }

    /// Fails on any option not in `known`, so typos do not pass silently.
    pub fn only(&self, known: &[&str]) -> Result<(), String> {
        match self.options.keys().find(|k| !known.contains(&k.as_str())) {
            Some(key) => Err(format!("unknown option --{key}")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(words: &[&str]) -> Result<Args, String> {
        Args::parse(words.iter().map(|w| w.to_string()))
    }

    #[test]
    fn splits_command_and_options() {
        let args = parse(&["zoo", "mint", "--class", "plain", "--amount", "5"]).unwrap();
        assert_eq!(args.command, ["zoo", "mint"]);
        assert_eq!(args.get("class"), Some("plain"));
        assert_eq!(args.number("amount", 0u32), Ok(5));
        let args = parse(&["matrix", "--verbose", "--adapter", "x"]).unwrap();
        assert!(args.flag("verbose"));
        assert_eq!(args.get("adapter"), Some("x"));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["run", "--class"]).is_err());
        assert!(parse(&["run", "--a", "1", "--a", "2"]).is_err());
        assert!(parse(&["run", "--a", "1", "stray"]).is_err());
        assert!(parse(&["run", "--a", "1"]).unwrap().only(&["b"]).is_err());
    }
}
