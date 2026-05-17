use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    Word,
    Char,
}

pub fn tokenize(source: &str, mode: Mode) -> Vec<String> {
    match mode {
        Mode::Word => source.split_whitespace().map(str::to_string).collect(),
        Mode::Char => source.chars().map(|c| c.to_string()).collect(),
    }
}

pub fn join(tokens: &[String], mode: Mode) -> String {
    let sep = match mode {
        Mode::Word => " ",
        Mode::Char => "",
    };
    tokens.join(sep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_tokenize_includes_whitespace() {
        let tokens = tokenize("ab c", Mode::Char);
        assert_eq!(tokens, vec!["a", "b", " ", "c"]);
    }

    #[test]
    fn char_join_is_concatenation() {
        let tokens = vec!["a".to_string(), "b".to_string()];
        assert_eq!(join(&tokens, Mode::Char), "ab");
    }
}
