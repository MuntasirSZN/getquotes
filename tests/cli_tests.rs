use clap::{CommandFactory, Parser};
use getquotes::cli::Args;
use getquotes::cli::Shell;

#[test]
fn test_cli_arguments() {
    // Test default values
    let default_args = Args::parse_from(["getquotes"]);
    assert_eq!(default_args.authors, None);
    assert_eq!(default_args.theme_color, None);
    assert_eq!(default_args.max_tries, None);
    assert_eq!(default_args.log_file, None);
    assert_eq!(default_args.rainbow_mode, None);
    assert_eq!(default_args.init_cache, None);
    assert!(!default_args.offline);
    assert!(!default_args.version);
    assert_eq!(default_args.config, None);
    assert_eq!(default_args.completion, None);
    assert_eq!(default_args.quote_style, None);
    assert_eq!(default_args.author_style, None);
    assert_eq!(default_args.nested_quote_style, None);
    assert_eq!(default_args.box_style, None);

    // Test setting authors
    let args = Args::parse_from(["getquotes", "--authors", "Author1,Author2"]);
    assert_eq!(args.authors, Some("Author1,Author2".to_string()));

    // Test setting theme color
    let args = Args::parse_from(["getquotes", "--theme-color", "#FF00FF"]);
    assert_eq!(args.theme_color, Some("#FF00FF".to_string()));

    // Test setting max tries
    let args = Args::parse_from(["getquotes", "--max-tries", "42"]);
    assert_eq!(args.max_tries, Some(42));

    // Test setting log file
    let args = Args::parse_from(["getquotes", "--log-file", "custom.log"]);
    assert_eq!(args.log_file, Some("custom.log".to_string()));

    // Test setting rainbow mode
    let args = Args::parse_from(["getquotes", "--rainbow-mode"]);
    assert_eq!(args.rainbow_mode, Some(true));

    // Test setting init cache (no value = all config authors)
    let args = Args::parse_from(["getquotes", "--init-cache"]);
    assert_eq!(args.init_cache, Some("".to_string()));

    // Test setting init cache with specific authors
    let args = Args::parse_from(["getquotes", "--init-cache", "Einstein,Tesla"]);
    assert_eq!(args.init_cache, Some("Einstein,Tesla".to_string()));

    // Test setting offline mode
    let args = Args::parse_from(["getquotes", "--offline"]);
    assert!(args.offline);

    // Test setting version flag
    let args = Args::parse_from(["getquotes", "--version"]);
    assert!(args.version);

    // Test setting config
    let args = Args::parse_from(["getquotes", "--config", "custom.toml"]);
    assert_eq!(args.config, Some("custom.toml".to_string()));

    // Test setting completion
    let args = Args::parse_from(["getquotes", "--completion", "bash"]);
    if let Some(shell) = args.completion {
        match shell {
            Shell::Bash => (), // This is expected
            _ => panic!("Expected Shell::Bash"),
        }
    } else {
        panic!("Expected Some(Shell::Bash)");
    }

    // Test short options
    let args = Args::parse_from([
        "getquotes",
        "-a",
        "Author1",
        "-t",
        "#FF0000",
        "-m",
        "25",
        "-l",
        "log.txt",
        "-r",
        "-i",
        "-o",
        "-v",
        "-C",
        "conf.toml",
    ]);
    assert_eq!(args.authors, Some("Author1".to_string()));
    assert_eq!(args.theme_color, Some("#FF0000".to_string()));
    assert_eq!(args.max_tries, Some(25));
    assert_eq!(args.log_file, Some("log.txt".to_string()));
    assert_eq!(args.rainbow_mode, Some(true));
    assert_eq!(args.init_cache, Some("".to_string()));
    assert!(args.offline);
    assert!(args.version);
    assert_eq!(args.config, Some("conf.toml".to_string()));
}

#[test]
fn test_style_flags() {
    let args = Args::parse_from([
        "getquotes",
        "--quote-style",
        "bold,bg:#112233",
        "--author-style",
        "italic,oklch(0.7 0.15 250)",
        "--nested-quote-style",
        "underline,ansi256(196)",
        "--box-style",
        "color-mix(in srgb, red, blue)",
    ]);
    assert_eq!(args.quote_style, Some("bold,bg:#112233".to_string()));
    assert_eq!(
        args.author_style,
        Some("italic,oklch(0.7 0.15 250)".to_string())
    );
    assert_eq!(
        args.nested_quote_style,
        Some("underline,ansi256(196)".to_string())
    );
    assert_eq!(
        args.box_style,
        Some("color-mix(in srgb, red, blue)".to_string())
    );
}

#[test]
fn test_command_factory() {
    let cmd = Args::command();
    assert_eq!(cmd.get_name(), "getquotes");
    // Ensure basic command structure is valid
    cmd.clone().build();
}
