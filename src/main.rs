use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "unminijs")]
#[command(about = "Unminify JavaScript code from URLs or files", long_about = None)]
struct Cli {
    /// URL to fetch JavaScript from
    #[arg(short, long, conflicts_with = "file")]
    url: Option<String>,

    /// File path to read JavaScript from
    #[arg(short, long, conflicts_with = "url")]
    file: Option<PathBuf>,

    /// Output file path (optional, prints to stdout if not provided)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// JavaScript code to unminify (optional)
    #[arg(short, long, conflicts_with_all = ["url", "file"])]
    code: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Get the JavaScript code from URL, file, or direct input
    let js_code = if let Some(url) = cli.url {
        fetch_from_url(&url)?
    } else if let Some(file) = cli.file {
        fs::read_to_string(&file)
            .with_context(|| format!("Failed to read file: {}", file.display()))?
    } else if let Some(code) = cli.code {
        code
    } else {
        anyhow::bail!("Please provide either --url, --file, or --code");
    };

    // Unminify the JavaScript
    let unminified = unminify_js(&js_code)?;

    // Output the result
    if let Some(output_path) = cli.output {
        fs::write(&output_path, &unminified)
            .with_context(|| format!("Failed to write to file: {}", output_path.display()))?;
        println!("Unminified JavaScript written to: {}", output_path.display());
    } else {
        println!("{}", unminified);
    }

    Ok(())
}

fn fetch_from_url(url: &str) -> Result<String> {
    let response = reqwest::blocking::get(url)
        .with_context(|| format!("Failed to fetch URL: {}", url))?;
    
    let text = response.text()
        .context("Failed to read response body")?;
    
    Ok(text)
}

fn unminify_js(code: &str) -> Result<String> {
    // Try to parse as JavaScript using syn (which handles JS-like syntax)
    // For pure JavaScript, we'll do basic formatting
    let formatted = basic_format_js(code);
    Ok(formatted)
}

fn basic_format_js(code: &str) -> String {
    let mut result = String::with_capacity(code.len() * 2);
    let mut indent_level = 0;
    let mut chars = code.chars().peekable();
    let mut in_string = false;
    let mut string_char = ' ';
    let mut in_comment = false;
    let mut in_multiline_comment = false;
    let mut prev_char = ' ';
    
    while let Some(ch) = chars.next() {
        // Handle strings
        if (ch == '"' || ch == '\'' || ch == '`') && prev_char != '\\' && !in_comment && !in_multiline_comment {
            if !in_string {
                in_string = true;
                string_char = ch;
            } else if ch == string_char {
                in_string = false;
            }
            result.push(ch);
            prev_char = ch;
            continue;
        }

        // Handle comments
        if !in_string {
            if ch == '/' && chars.peek() == Some(&'/') && !in_multiline_comment {
                result.push(ch);
                result.push(chars.next().unwrap());
                in_comment = true;
                prev_char = '/';
                continue;
            }
            
            if ch == '/' && chars.peek() == Some(&'*') {
                result.push(ch);
                result.push(chars.next().unwrap());
                in_multiline_comment = true;
                prev_char = '*';
                continue;
            }

            if in_multiline_comment && ch == '*' && chars.peek() == Some(&'/') {
                result.push(ch);
                result.push(chars.next().unwrap());
                in_multiline_comment = false;
                prev_char = '/';
                continue;
            }

            if in_comment && ch == '\n' {
                in_comment = false;
                result.push('\n');
                result.push_str(&"  ".repeat(indent_level));
                prev_char = ch;
                continue;
            }
        }

        if in_string || in_comment || in_multiline_comment {
            result.push(ch);
            prev_char = ch;
            continue;
        }

        // Format based on character
        match ch {
            '{' => {
                result.push(' ');
                result.push(ch);
                result.push('\n');
                indent_level += 1;
                result.push_str(&"  ".repeat(indent_level));
            }
            '}' => {
                if indent_level > 0 {
                    indent_level -= 1;
                }
                result.push('\n');
                result.push_str(&"  ".repeat(indent_level));
                result.push(ch);
            }
            ';' => {
                result.push(ch);
                if chars.peek().is_some() && chars.peek() != Some(&'}') {
                    result.push('\n');
                    result.push_str(&"  ".repeat(indent_level));
                }
            }
            ',' => {
                result.push(ch);
                result.push(' ');
            }
            ':' => {
                result.push(ch);
                result.push(' ');
            }
            '=' | '+' | '-' | '*' | '/' | '%' | '&' | '|' | '^' | '!' | '<' | '>' => {
                if prev_char != ' ' && !is_operator(prev_char) {
                    result.push(' ');
                }
                result.push(ch);
                if chars.peek() != Some(&'=') && !is_operator(chars.peek().copied().unwrap_or(' ')) {
                    result.push(' ');
                }
            }
            '\n' | '\r' => {
                // Skip original newlines, we control them
            }
            ' ' | '\t' => {
                // Skip original whitespace, we control it
                if prev_char != ' ' {
                    result.push(' ');
                }
            }
            _ => {
                result.push(ch);
            }
        }
        
        prev_char = ch;
    }

    result
}

fn is_operator(ch: char) -> bool {
    matches!(ch, '=' | '+' | '-' | '*' | '/' | '%' | '&' | '|' | '^' | '!' | '<' | '>')
}
