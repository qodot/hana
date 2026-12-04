use std::fs;
use std::path::{Path, PathBuf};

// --- Options ---

pub struct InitOptions {
    pub global: bool,
    pub force: bool,
    pub dry_run: bool,
}

// --- Ok ---

#[derive(Debug)]
pub enum InitOk {
    /// Config file created
    Created { path: PathBuf },
    /// Dry-run: show content only
    DryRun { path: String, content: String },
}

// --- Error ---

#[derive(Debug)]
pub enum InitError {
    /// Config file already exists (without --force)
    AlreadyExists { path: PathBuf },
    /// Failed to create directory
    CreateDir {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Failed to write file
    WriteFile {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for InitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyExists { path } => {
                write!(
                    f,
                    "already exists: {}\n  use --force to overwrite.",
                    path.display()
                )
            }
            Self::CreateDir { path, source } => {
                write!(
                    f,
                    "failed to create directory ({}): {source}",
                    path.display()
                )
            }
            Self::WriteFile { path, source } => {
                write!(f, "failed to write file ({}): {source}", path.display())
            }
        }
    }
}

// --- pub fn run ---

pub fn run(opts: &InitOptions, base_dir: &Path) -> Result<InitOk, InitError> {
    let template = config_template(opts.global);

    if opts.dry_run {
        let path = if opts.global {
            "~/.agents/hana.toml"
        } else {
            ".agents/hana.toml"
        };
        return Ok(InitOk::DryRun {
            path: path.to_string(),
            content: template.to_string(),
        });
    }

    let config_path = base_dir.join(".agents").join("hana.toml");

    if config_path.exists() && !opts.force {
        return Err(InitError::AlreadyExists { path: config_path });
    }

    if let Some(parent) = config_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(|e| InitError::CreateDir {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
    }

    fs::write(&config_path, template).map_err(|e| InitError::WriteFile {
        path: config_path.clone(),
        source: e,
    })?;

    Ok(InitOk::Created { path: config_path })
}

// --- Internal ---

pub const PROJECT_CONFIG: &str = r#"# hana - AI coding agent sync config
# https://github.com/qodot/hana

[source]
skills_path = ".agents/skills"
skills_path_global = "~/.agents/skills"
instruction_path = "AGENTS.md"
instruction_path_global = "~/.agents/AGENTS.md"

[target.claude]
skills = true
instructions = true
skills_path = ".claude/skills"
skills_path_global = ".claude/skills"
instruction_path = "CLAUDE.md"
instruction_path_global = ".claude/CLAUDE.md"

[target.codex]
skills = true
instructions = true
skills_path = ".agents/skills"
skills_path_global = ".agents/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".codex/AGENTS.md"

[target.pi]
skills = true
instructions = true
skills_path = ".pi/skills"
skills_path_global = ".pi/agent/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".pi/agent/AGENTS.md"

[target.opencode]
skills = true
instructions = true
skills_path = ".opencode/skills"
skills_path_global = ".config/opencode/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".config/opencode/AGENTS.md"

[target.gemini]
skills = true
instructions = true
skills_path = ".agents/skills"
skills_path_global = ".gemini/config/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".gemini/config/AGENTS.md"
"#;

pub const GLOBAL_CONFIG: &str = r#"# hana - AI coding agent global sync config
# https://github.com/qodot/hana

[source]
skills_path = ".agents/skills"
skills_path_global = "~/.agents/skills"
instruction_path = "AGENTS.md"
instruction_path_global = "~/.agents/AGENTS.md"

[target.claude]
skills = true
instructions = true
skills_path = ".claude/skills"
skills_path_global = ".claude/skills"
instruction_path = "CLAUDE.md"
instruction_path_global = ".claude/CLAUDE.md"

[target.codex]
skills = true
instructions = true
skills_path = ".agents/skills"
skills_path_global = ".agents/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".codex/AGENTS.md"

[target.pi]
skills = true
instructions = true
skills_path = ".pi/skills"
skills_path_global = ".pi/agent/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".pi/agent/AGENTS.md"

[target.opencode]
skills = true
instructions = true
skills_path = ".opencode/skills"
skills_path_global = ".config/opencode/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".config/opencode/AGENTS.md"

[target.gemini]
skills = true
instructions = true
skills_path = ".agents/skills"
skills_path_global = ".gemini/config/skills"
instruction_path = "AGENTS.md"
instruction_path_global = ".gemini/config/AGENTS.md"
"#;

fn config_template(global: bool) -> &'static str {
    if global {
        GLOBAL_CONFIG
    } else {
        PROJECT_CONFIG
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn opts(global: bool, force: bool, dry_run: bool) -> InitOptions {
        InitOptions {
            global,
            force,
            dry_run,
        }
    }

    #[test]
    fn test_init_creates_config() {
        let tmp = TempDir::new().unwrap();
        let result = run(&opts(false, false, false), tmp.path());
        assert!(matches!(result, Ok(InitOk::Created { .. })));

        let config = tmp.path().join(".agents").join("hana.toml");
        assert!(config.exists());
        assert_eq!(fs::read_to_string(&config).unwrap(), PROJECT_CONFIG);
    }

    #[test]
    fn test_init_fails_if_exists() {
        let tmp = TempDir::new().unwrap();
        let agents_dir = tmp.path().join(".agents");
        fs::create_dir_all(&agents_dir).unwrap();
        fs::write(agents_dir.join("hana.toml"), "existing").unwrap();

        let result = run(&opts(false, false, false), tmp.path());
        assert!(matches!(result, Err(InitError::AlreadyExists { .. })));
    }

    #[test]
    fn test_init_force_overwrites() {
        let tmp = TempDir::new().unwrap();
        let agents_dir = tmp.path().join(".agents");
        fs::create_dir_all(&agents_dir).unwrap();
        fs::write(agents_dir.join("hana.toml"), "old content").unwrap();

        let result = run(&opts(false, true, false), tmp.path());
        assert!(matches!(result, Ok(InitOk::Created { .. })));

        let content = fs::read_to_string(agents_dir.join("hana.toml")).unwrap();
        assert_eq!(content, PROJECT_CONFIG);
    }

    #[test]
    fn test_init_dry_run() {
        let tmp = TempDir::new().unwrap();
        let result = run(&opts(false, false, true), tmp.path());
        assert!(matches!(result, Ok(InitOk::DryRun { .. })));

        if let Ok(InitOk::DryRun { path, content }) = result {
            assert!(path.contains("hana.toml"));
            assert_eq!(content, PROJECT_CONFIG);
        }

        assert!(!tmp.path().join(".agents").join("hana.toml").exists());
    }

    #[test]
    fn test_init_global_uses_global_template() {
        let tmp = TempDir::new().unwrap();
        let result = run(&opts(true, false, false), tmp.path());
        assert!(matches!(result, Ok(InitOk::Created { .. })));

        let content = fs::read_to_string(tmp.path().join(".agents/hana.toml")).unwrap();
        assert!(content.contains("~/.agents/skills"));
        assert!(content.contains("~/.agents/AGENTS.md"));
        assert_eq!(content, GLOBAL_CONFIG);
    }

    #[test]
    fn test_init_dry_run_global_shows_global_template() {
        let tmp = TempDir::new().unwrap();
        let result = run(&opts(true, false, true), tmp.path());
        if let Ok(InitOk::DryRun { content, .. }) = result {
            assert!(content.contains("~/.agents/skills"));
        } else {
            panic!("expected DryRun");
        }
    }

    #[test]
    fn test_init_global_uses_base_dir() {
        let tmp = TempDir::new().unwrap();
        let result = run(&opts(true, false, false), tmp.path());
        assert!(matches!(result, Ok(InitOk::Created { .. })));

        let config = tmp.path().join(".agents").join("hana.toml");
        assert!(config.exists());
    }

    #[test]
    fn test_init_creates_agents_directory() {
        let tmp = TempDir::new().unwrap();
        assert!(!tmp.path().join(".agents").exists());

        run(&opts(false, false, false), tmp.path()).unwrap();
        assert!(tmp.path().join(".agents").exists());
    }
}
