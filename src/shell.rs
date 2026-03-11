/// Generate shell hook code for the specified shell.
///
/// The hook arranges for `magic export <shell>` to be evaluated after every
/// directory change, analogous to how direnv hooks work.
pub fn generate_hook(shell: &str) -> Option<String> {
    match shell {
        "bash" => Some(bash_hook()),
        "zsh" => Some(zsh_hook()),
        "fish" => Some(fish_hook()),
        _ => None,
    }
}

fn bash_hook() -> String {
    r#"# magic shell hook (bash)
_magic_hook() {
    local _magic_exit=$?
    eval "$(magic export bash 2>/dev/null)"
    return $_magic_exit
}
if ! [[ "${PROMPT_COMMAND:-}" =~ _magic_hook ]]; then
    PROMPT_COMMAND="_magic_hook${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
fi"#
    .to_string()
}

fn zsh_hook() -> String {
    r#"# magic shell hook (zsh)
_magic_hook() {
    eval "$(magic export zsh 2>/dev/null)"
}
autoload -Uz add-zsh-hook
add-zsh-hook chpwd _magic_hook
_magic_hook"#
        .to_string()
}

fn fish_hook() -> String {
    r#"# magic shell hook (fish)
function _magic_hook --on-variable PWD
    status --is-command-substitution; and return
    eval (magic export fish 2>/dev/null)
end
_magic_hook"#
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bash_hook_contains_prompt_command() {
        let hook = generate_hook("bash").unwrap();
        assert!(hook.contains("PROMPT_COMMAND"));
        assert!(hook.contains("magic export bash"));
    }

    #[test]
    fn test_zsh_hook_contains_chpwd() {
        let hook = generate_hook("zsh").unwrap();
        assert!(hook.contains("add-zsh-hook chpwd"));
        assert!(hook.contains("magic export zsh"));
    }

    #[test]
    fn test_fish_hook_contains_on_variable_pwd() {
        let hook = generate_hook("fish").unwrap();
        assert!(hook.contains("--on-variable PWD"));
        assert!(hook.contains("magic export fish"));
    }

    #[test]
    fn test_unknown_shell_returns_none() {
        assert!(generate_hook("powershell").is_none());
    }
}
