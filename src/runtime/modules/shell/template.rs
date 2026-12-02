use boa_engine::{Context, JsArgs, JsResult, JsValue, js_string, object::builtins::JsArray};
use boa_gc::{Finalize, Trace};

use super::shell_error;

#[derive(Clone, Trace, Finalize)]
pub(super) struct ShellWords {
    words: Vec<ShellWord>,
}

#[derive(Clone, Default, Trace, Finalize)]
struct ShellWord {
    text: String,
    expand_home: bool,
}

impl ShellWords {
    pub(super) fn program(&self) -> &str {
        &self.words[0].text
    }

    pub(super) fn expand(&self, home: Option<&str>) -> Result<Vec<String>, String> {
        self.words
            .iter()
            .map(|word| {
                let mut text = word.text.clone();
                if word.expand_home {
                    if let Some(home) = home {
                        text.replace_range(..1, home);
                    }
                }
                if text.contains('\0') {
                    return Err("shell arguments cannot contain NUL".into());
                }
                Ok(text)
            })
            .collect()
    }
}

pub(super) fn template_shell(args: &[JsValue], context: &mut Context) -> JsResult<ShellWords> {
    let template = args
        .get_or_undefined(0)
        .as_object()
        .ok_or_else(|| shell_error("$ must be called as a tagged template"))?;
    let raw = template
        .get(js_string!("raw"), context)?
        .as_object()
        .ok_or_else(|| shell_error("$ must be called as a tagged template"))?;
    let raw = JsArray::from_object(raw)?;
    if raw.length(context)? != args.len() as u64 || args.is_empty() {
        return Err(shell_error("invalid shell template"));
    }
    // For $`echo pre${value}post`, call segment("echo pre"), interpolate(value),
    // then segment("post"). finish() collects the command and its arguments.
    let mut lexer = ShellLexer::default();
    for (index, argument) in args.iter().enumerate() {
        if index != 0 {
            if let Some(array) = argument
                .as_object()
                .and_then(|object| JsArray::from_object(object).ok())
            {
                let length = array.length(context)?;
                for index in 0..length {
                    if index != 0 {
                        lexer.push_word();
                    }
                    let value = array.get(index, context)?;
                    interpolate(&mut lexer, &value, context)?;
                }
            } else {
                interpolate(&mut lexer, argument, context)?;
            }
        }
        let text = raw.get(index as u32, context)?;
        let text = text
            .as_string()
            .ok_or_else(|| shell_error("invalid shell template segment"))?
            .to_std_string()
            .map_err(|_| shell_error("shell contains invalid Unicode"))?;
        lexer.segment(&text).map_err(shell_error)?;
    }
    lexer.finish().map_err(shell_error)
}

fn interpolate(lexer: &mut ShellLexer, value: &JsValue, context: &mut Context) -> JsResult<()> {
    let value = value
        .to_string(context)?
        .to_std_string()
        .map_err(|_| shell_error("shell argument contains invalid Unicode"))?;
    lexer.interpolate(&value);
    Ok(())
}

/// The lexer, to split a template into a command and arguments.
#[derive(Default)]
struct ShellLexer {
    // Completed words.
    words: Vec<ShellWord>,
    // Current word.
    word: ShellWord,
    // If the word is building now.
    word_started: bool,
    // Open single or double quote, or None when outside quotes.
    quote: Option<char>,
}

impl ShellLexer {
    /// Appends an interpolated value.
    fn interpolate(&mut self, value: &str) {
        self.word_started = true;
        self.word.text.push_str(value);
    }

    /// Parses template text.
    fn segment(&mut self, text: &str) -> Result<(), String> {
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            // Inside single quotes, only the closing quote has special meaning.
            if self.quote == Some('\'') {
                if ch == '\'' {
                    self.quote = None;
                } else {
                    self.word.text.push(ch);
                }
                continue;
            }

            // Otherwises...
            match ch {
                '\\' => {
                    let next = chars.next().ok_or("dangling escape in shell template")?;
                    if self.quote == Some('"') && !matches!(next, '"' | '\\' | '$' | '`' | '\n') {
                        self.word.text.push('\\');
                    }
                    if next != '\n' {
                        self.word_started = true;
                        self.word.text.push(next);
                    }
                }
                '~' if !self.word_started && self.quote.is_none() => {
                    self.word.expand_home = true;
                    self.word_started = true;
                    self.word.text.push(ch);
                }
                '"' => {
                    self.word_started = true;
                    self.quote = if self.quote.is_some() { None } else { Some(ch) };
                }
                '\'' if self.quote.is_none() => {
                    self.word_started = true;
                    self.quote = Some(ch);
                }
                '`' => return Err("shell substitution is not supported".into()),
                '$' if chars.peek() == Some(&'(') => {
                    return Err("shell substitution is not supported".into());
                }
                '|' | '&' | ';' | '<' | '>' if self.quote.is_none() => {
                    return Err(format!(
                        "shell operator '{ch}' is not supported; $ runs a single program"
                    ));
                }
                ch if ch.is_whitespace() && self.quote.is_none() => self.push_word(),
                _ => {
                    self.word_started = true;
                    self.word.text.push(ch);
                }
            }
        }
        Ok(())
    }

    /// Collects the current word at a separator or end of input, ignoring
    /// repeated whitespace.
    fn push_word(&mut self) {
        if self.word_started {
            let mut word = std::mem::take(&mut self.word);
            word.expand_home &= word.text == "~" || word.text.starts_with("~/");
            self.words.push(word);
            self.word_started = false;
        }
    }

    /// Collects the last word and validates closed quotes, a nonempty command,
    /// and no NUL bytes.
    fn finish(mut self) -> Result<ShellWords, String> {
        if self.quote.is_some() {
            return Err("unclosed quote in shell template".into());
        }
        self.push_word();
        if self.words.first().is_none_or(|word| word.text.is_empty()) {
            return Err("shell must name a nonempty program".into());
        }
        if self.words.iter().any(|word| word.text.contains('\0')) {
            return Err("shell arguments cannot contain NUL".into());
        }
        Ok(ShellWords { words: self.words })
    }
}

#[cfg(test)]
mod tests {
    use super::ShellLexer;

    fn lex(text: &str) -> Result<Vec<String>, String> {
        let mut lexer = ShellLexer::default();
        lexer.segment(text)?;
        lexer.finish()?.expand(None)
    }

    #[test]
    fn parses_arguments() {
        let cases: &[(&str, &[&str])] = &[
            (
                " \t echo  hello\n\u{4e16}\u{754c} \r\n",
                &["echo", "hello", "\u{4e16}\u{754c}"],
            ),
            (
                r#"echo 'hello world' "" ''"#,
                &["echo", "hello world", "", ""],
            ),
            (r#"echo pre"mid dle"'post'"#, &["echo", "premid dlepost"]),
            (
                r#"echo '\path "quoted" $(cmd) `cmd` | & ; < >'"#,
                &["echo", r#"\path "quoted" $(cmd) `cmd` | & ; < >"#],
            ),
            (
                r#"echo hello\ world \"\'\\\|\&\;\<\>\`\$(cmd)"#,
                &["echo", "hello world", "\"'\\|&;<>`$(cmd)"],
            ),
            (
                r#"echo "\q \" \\ \$ \` ' | & ; < >""#,
                &["echo", r#"\q " \ $ ` ' | & ; < >"#],
            ),
            (
                "echo \\\n hello\\\nworld \"a\\\nb\"",
                &["echo", "helloworld", "ab"],
            ),
        ];
        for &(input, expected) in cases {
            assert_eq!(lex(input).unwrap(), expected, "{input:?}");
        }
    }

    #[test]
    fn rejects_invalid_syntax() {
        for input in [
            "",
            " \t\n",
            "''",
            "\"\" argument", // Empty program.
            "echo 'unfinished",
            "echo \"unfinished",
            "echo \\",
            "echo \"\\",
            "ec\0ho",
            "echo a\0b",
            "echo $(cmd)",
            "echo `cmd`",
            "echo \"$(cmd)\"",
            "echo \"`cmd`\"",
        ] {
            assert!(lex(input).is_err(), "{input:?}");
        }
        for operator in ['|', '&', ';', '<', '>'] {
            assert_eq!(
                lex(&format!("echo left{operator}right")).unwrap_err(),
                format!("shell operator '{operator}' is not supported; $ runs a single program")
            );
        }
    }

    #[test]
    fn interpolation_stays_literal() {
        for quote in ["", "'", "\""] {
            for value in ["", "hello world\n'\"\\; | & < > $(cmd) `cmd`"] {
                let mut lexer = ShellLexer::default();
                lexer.segment(&format!("echo {quote}")).unwrap();
                lexer.interpolate(value);
                lexer.segment(&format!("{quote} tail")).unwrap();
                assert_eq!(
                    lexer.finish().unwrap().expand(None).unwrap(),
                    ["echo", value, "tail"],
                    "{quote:?}, {value:?}"
                );
            }
        }
        let mut lexer = ShellLexer::default();
        lexer.segment("echo pre").unwrap();
        lexer.interpolate("mid dle");
        lexer.segment("post").unwrap();
        assert_eq!(
            lexer.finish().unwrap().expand(None).unwrap(),
            ["echo", "premid dlepost"]
        );

        for (prefix, value) in [("", ""), ("echo ", "a\0b")] {
            let mut lexer = ShellLexer::default();
            lexer.segment(prefix).unwrap();
            lexer.interpolate(value);
            assert!(lexer.finish().is_err(), "{prefix:?}, {value:?}");
        }
    }
}
