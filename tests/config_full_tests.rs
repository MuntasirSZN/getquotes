mod common;

use getquotes::config::{
    default_author_style, default_authors, default_box_corners, default_layout, default_log_file,
    default_max_tries, default_nested_quote_style, default_quote_style, default_rainbow_mode,
    default_theme_color, get_config_path, load_or_create_config, load_or_create_config_from_path,
    parse_hex_color,
};
use std::fs::{self};
use tempfile::TempDir;

#[test]
fn test_default_config_values() {
    let authors = default_authors();
    assert!(!authors.is_empty());
    assert!(authors.contains(&"Albert Einstein".to_string()));

    let theme_color = default_theme_color();
    assert_eq!(theme_color, "#B7FFFA");

    let quote_style = default_quote_style();
    assert_eq!(quote_style, "bold");

    let author_style = default_author_style();
    assert_eq!(author_style, "green");

    let nested_quote_style = default_nested_quote_style();
    assert_eq!(nested_quote_style, "");

    let max_tries = default_max_tries();
    assert_eq!(max_tries, 30);

    let log_file = default_log_file();
    assert_eq!(log_file, "getquotes.log");

    let rainbow_mode = default_rainbow_mode();
    assert!(!rainbow_mode);

    let layout = default_layout();
    assert_eq!(layout, getquotes::config::Layout::Default);

    let box_corners = default_box_corners();
    assert_eq!(box_corners, getquotes::config::BoxCorners::Pointy);
}

#[test]
fn test_hex_color_parsing_valid_formats() {
    // Test with hash
    assert_eq!(parse_hex_color("#FF0000"), Some((255, 0, 0)));

    // Test without hash
    assert_eq!(parse_hex_color("FF0000"), Some((255, 0, 0)));

    // Test lowercase
    assert_eq!(parse_hex_color("#ff0000"), Some((255, 0, 0)));

    // Test mixed case
    assert_eq!(parse_hex_color("#Ff00Dd"), Some((255, 0, 221)));

    // Test shorthand and alpha forms (alpha dropped)
    assert_eq!(parse_hex_color("#F00"), Some((255, 0, 0)));
    assert_eq!(parse_hex_color("#FF00"), Some((255, 255, 0)));
    assert_eq!(parse_hex_color("#FF000080"), Some((255, 0, 0)));
}

#[test]
fn test_hex_color_parsing_invalid_formats() {
    // Test invalid characters
    assert_eq!(parse_hex_color("#GGGGGG"), None);

    // Test too short (invalid lengths only; 3/4-digit shorthand is valid)
    assert_eq!(parse_hex_color("#FF"), None);
    assert_eq!(parse_hex_color("#F"), None);

    // Test too long
    assert_eq!(parse_hex_color("#FF00000"), None);

    // Test empty string
    assert_eq!(parse_hex_color(""), None);
}

#[test]
fn test_get_config_path() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (_guard, _temp_dir) = common::setup_temp_home()?;

    let config_path = get_config_path()?;

    assert!(config_path.ends_with(".config/getquotes/config.toml"));

    let parent = config_path.parent().unwrap();
    assert!(parent.exists());

    Ok(())
}

#[test]
fn test_load_or_create_config_new_file() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (_guard, _temp_dir) = common::setup_temp_home()?;

    // Get the config path and make sure it doesn't exist
    let config_path = get_config_path()?;
    assert!(!config_path.exists());

    // Load the config, which should create a new one
    let config = load_or_create_config()?;

    // Verify default values
    assert_eq!(config.theme_color, default_theme_color());
    assert_eq!(config.quote_style, default_quote_style());
    assert_eq!(config.author_style, default_author_style());
    assert_eq!(config.nested_quote_style, default_nested_quote_style());
    assert_eq!(config.max_tries, default_max_tries());
    assert_eq!(config.log_file, default_log_file());
    assert!(!config.rainbow_mode);
    assert_eq!(config.layout, default_layout());
    assert_eq!(config.box_corners, default_box_corners());
    assert_eq!(config.authors, default_authors());

    // Verify file was created
    assert!(config_path.exists());

    // Read the file and check the content
    let content = fs::read_to_string(&config_path)?;
    let parsed_config: getquotes::config::Config = toml::from_str(&content)?;

    assert_eq!(parsed_config.theme_color, config.theme_color);

    Ok(())
}

#[test]
fn test_load_or_create_config_existing_file() -> Result<(), Box<dyn std::error::Error + Send + Sync>>
{
    let (_guard, _temp_dir) = common::setup_temp_home()?;

    // Get the config path and create a custom config
    let config_path = get_config_path()?;

    // Create a parent directory
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Create custom config contents
    let custom_config = r#"
        authors = ["Custom Author"]
        theme_color = "FF5500"
        quote_style = "italic,rgb(255, 100, 0)"
        author_style = "bold,linear-gradient(#00ff00, #0000ff)"
        nested_quote_style = "underline"
        max_tries = 50
        log_file = "custom.log"
        rainbow_mode = true
        layout = "box"
        box_corners = "rounded"
    "#;

    // Write the custom config
    fs::write(&config_path, custom_config)?;

    // Load the config
    let config = load_or_create_config()?;

    // Verify custom values
    assert_eq!(config.theme_color, "FF5500");
    assert_eq!(config.quote_style, "italic,rgb(255, 100, 0)");
    assert_eq!(
        config.author_style,
        "bold,linear-gradient(#00ff00, #0000ff)"
    );
    assert_eq!(config.nested_quote_style, "underline");
    assert_eq!(config.max_tries, 50);
    assert_eq!(config.log_file, "custom.log");
    assert!(config.rainbow_mode);
    assert_eq!(config.layout, getquotes::config::Layout::Box);
    assert_eq!(config.box_corners, getquotes::config::BoxCorners::Rounded);
    assert_eq!(config.authors, vec!["Custom Author"]);

    Ok(())
}

#[test]
fn test_load_or_create_config_from_path() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let temp_dir = TempDir::new()?;
    let custom_path = temp_dir.path().join("custom_config.toml");

    // The file doesn't exist yet
    assert!(!custom_path.exists());

    // Load/create config from the custom path
    let config = load_or_create_config_from_path(custom_path.to_str().unwrap())?;

    // Verify the file was created with default values
    assert!(custom_path.exists());
    assert_eq!(config.theme_color, default_theme_color());

    // Now modify the file and reload
    let custom_config = r#"
        authors = ["Custom Author From Path"]
        theme_color = "AABBCC"
        quote_style = "bold,hsl(200, 100%, 50%)"
        author_style = "italic"
        nested_quote_style = "underline"
        max_tries = 99
        log_file = "path_custom.log"
        rainbow_mode = true
        layout = "box"
        box_corners = "rounded"
    "#;

    fs::write(&custom_path, custom_config)?;

    // Reload the config
    let reloaded_config = load_or_create_config_from_path(custom_path.to_str().unwrap())?;

    // Verify the modified values
    assert_eq!(reloaded_config.theme_color, "AABBCC");
    assert_eq!(reloaded_config.quote_style, "bold,hsl(200, 100%, 50%)");
    assert_eq!(reloaded_config.author_style, "italic");
    assert_eq!(reloaded_config.nested_quote_style, "underline");
    assert_eq!(reloaded_config.max_tries, 99);
    assert_eq!(reloaded_config.log_file, "path_custom.log");
    assert!(reloaded_config.rainbow_mode);
    assert_eq!(reloaded_config.layout, getquotes::config::Layout::Box);
    assert_eq!(
        reloaded_config.box_corners,
        getquotes::config::BoxCorners::Rounded
    );
    assert_eq!(reloaded_config.authors, vec!["Custom Author From Path"]);

    Ok(())
}
