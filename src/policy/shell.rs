//! Read only the program of each command as written, without shell expansion.

/// The first directly started harness, excluding commands that start no session.
pub fn harness(command: &str) -> Option<String> {
    programs(command).find_map(|(program, args)| {
        let program = program.as_str();
        if !matches!(program, "claude" | "codex") {
            return None;
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let no_session = matches!(
            args.first(),
            Some(&"--version" | &"-v" | &"-V" | &"--help" | &"-h")
        ) || (program == "claude" && args == ["auth", "status"])
            || (program == "codex" && args == ["login", "status"]);
        (!no_session).then(|| program.to_owned())
    })
}

pub(crate) fn programs(command: &str) -> impl Iterator<Item = (String, Vec<String>)> {
    let mut commands = vec![Vec::new()];
    let mut word = String::new();
    let mut started = false;
    let mut quote = None;
    let mut chars = command.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && quote != Some('\'') {
            if let Some(next) = chars.next()
                && next != '\n'
            {
                word.push(next);
                started = true;
            }
        } else if let Some(end) = quote {
            if ch == end {
                quote = None;
            } else {
                word.push(ch);
            }
        } else if matches!(ch, '\'' | '"') {
            quote = Some(ch);
            started = true;
        } else if matches!(ch, ';' | '&' | '|' | '\n') || ch.is_whitespace() {
            if started {
                commands
                    .last_mut()
                    .expect("one command is always present")
                    .push(std::mem::take(&mut word));
                started = false;
            }
            if matches!(ch, ';' | '&' | '|' | '\n') {
                commands.push(Vec::new());
            }
        } else {
            word.push(ch);
            started = true;
        }
    }
    if started {
        commands
            .last_mut()
            .expect("one command is always present")
            .push(word);
    }
    commands.into_iter().filter_map(|words| {
        let mut words = words.into_iter().skip_while(|word| assignment(word));
        let program = words.next()?.rsplit('/').next()?.to_owned();
        Some((program, words.collect()))
    })
}

fn assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().enumerate().all(|(index, ch)| {
                ch == '_' || ch.is_ascii_alphabetic() || (index > 0 && ch.is_ascii_digit())
            })
    })
}
